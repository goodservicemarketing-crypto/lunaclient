use crate::error::{LunaError, LunaResult};
use serde::{Deserialize, Serialize};
use serde_json::json;

const MS_DEVICE_CODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const MS_TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const XBL_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_AUTH_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_LOGIN_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
const MC_ENTITLEMENTS_URL: &str = "https://api.minecraftservices.com/entitlements/mcstore";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCodeResponse {
    pub user_code: String,
    pub device_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftAccount {
    pub uuid: String,
    pub username: String,
    pub skin_url: Option<String>,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at_epoch: i64,
    pub owns_minecraft: bool,
}

pub async fn start_device_code_flow(client_id: &str) -> LunaResult<DeviceCodeResponse> {
    if client_id.trim().is_empty() {
        return Err(LunaError::Auth(
            "Microsoft Azure App client_id is not configured. Register an Azure AD app and set LUNACLIENT_MS_CLIENT_ID.".into(),
        ));
    }
    let client = reqwest::Client::new();
    let resp = client
        .post(MS_DEVICE_CODE_URL)
        .form(&[
            ("client_id", client_id),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await?
        .error_for_status()?
        .json::<DeviceCodeResponse>()
        .await?;
    Ok(resp)
}

pub async fn exchange_ms_token_for_minecraft(
    ms_access_token: &str,
    ms_refresh_token: Option<String>,
) -> LunaResult<MinecraftAccount> {
    let client = reqwest::Client::new();

    // Step 1: Xbox Live authentication
    let xbl_resp: serde_json::Value = client
        .post(XBL_AUTH_URL)
        .json(&json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={ms_access_token}")
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let xbl_token = xbl_resp["Token"]
        .as_str()
        .ok_or_else(|| LunaError::Auth("Missing Xbox Live token".into()))?;
    let user_hash = xbl_resp["DisplayClaims"]["xui"][0]["uhs"]
        .as_str()
        .ok_or_else(|| LunaError::Auth("Missing Xbox user hash (uhs)".into()))?;

    // Step 2: XSTS authorization
    let xsts_resp: serde_json::Value = client
        .post(XSTS_AUTH_URL)
        .json(&json!({
            "Properties": {
                "SandboxId": "RETAIL",
                "UserTokens": [xbl_token]
            },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let xsts_token = xsts_resp["Token"]
        .as_str()
        .ok_or_else(|| LunaError::Auth("Missing XSTS token".into()))?;

    // Step 3: Minecraft Services login
    let mc_auth: serde_json::Value = client
        .post(MC_LOGIN_URL)
        .json(&json!({
            "identityToken": format!("XBL3.0 x={user_hash};{xsts_token}")
        }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let mc_token = mc_auth["access_token"]
        .as_str()
        .ok_or_else(|| LunaError::Auth("Missing Minecraft access token".into()))?
        .to_string();
    let expires_in = mc_auth["expires_in"].as_i64().unwrap_or(86400);

    // Step 4: Ownership / entitlement check
    let ent_resp: serde_json::Value = client
        .get(MC_ENTITLEMENTS_URL)
        .bearer_auth(&mc_token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let owns = ent_resp["items"]
        .as_array()
        .map(|items| {
            items.iter().any(|i| {
                let name = i["name"].as_str().unwrap_or("");
                name == "product_minecraft" || name == "game_minecraft"
            })
        })
        .unwrap_or(false);

    if !owns {
        return Err(LunaError::Auth(
            "This Microsoft account does not own Minecraft: Java Edition.".into(),
        ));
    }

    // Step 5: Retrieve profile
    let profile: serde_json::Value = client
        .get(MC_PROFILE_URL)
        .bearer_auth(&mc_token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let uuid = profile["id"]
        .as_str()
        .ok_or_else(|| LunaError::Auth("Missing Minecraft profile UUID".into()))?
        .to_string();
    let username = profile["name"]
        .as_str()
        .ok_or_else(|| LunaError::Auth("Missing Minecraft username".into()))?
        .to_string();
    let skin_url = profile["skins"]
        .as_array()
        .and_then(|s| s.iter().find(|k| k["state"].as_str() == Some("ACTIVE")))
        .and_then(|k| k["url"].as_str())
        .map(|s| s.to_string());

    Ok(MinecraftAccount {
        uuid,
        username,
        skin_url,
        access_token: mc_token,
        refresh_token: ms_refresh_token,
        expires_at_epoch: chrono::Utc::now().timestamp() + expires_in,
        owns_minecraft: true,
    })
}

pub async fn poll_device_code_once(
    client_id: &str,
    device_code: &str,
) -> LunaResult<Option<(String, Option<String>)>> {
    let client = reqwest::Client::new();
    let resp: serde_json::Value = client
        .post(MS_TOKEN_URL)
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", client_id),
            ("device_code", device_code),
        ])
        .send()
        .await?
        .json()
        .await?;

    if let Some(err) = resp["error"].as_str() {
        if err == "authorization_pending" || err == "slow_down" {
            return Ok(None);
        }
        return Err(LunaError::Auth(format!(
            "Microsoft OAuth error: {}",
            resp["error_description"].as_str().unwrap_or(err)
        )));
    }

    let access_token = resp["access_token"]
        .as_str()
        .ok_or_else(|| LunaError::Auth("Missing access_token in Microsoft response".into()))?
        .to_string();
    let refresh_token = resp["refresh_token"].as_str().map(|s| s.to_string());
    Ok(Some((access_token, refresh_token)))
}
