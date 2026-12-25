use crate::error::{LunaError, LunaResult};
use crate::profiles::Profile;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::process::{Child, Command};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchAccount {
    pub uuid: String,
    pub username: String,
    pub access_token: String,
    pub user_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchConfig {
    pub java_bin: PathBuf,
    pub base_dir: PathBuf,
    pub profile: Profile,
    pub main_class: String,
    pub classpath: Vec<PathBuf>,
    pub natives_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub asset_index: String,
    pub account: LaunchAccount,
}

impl LaunchConfig {
    pub fn build_command(&self) -> LunaResult<Command> {
        if !self.java_bin.exists() && self.java_bin != Path::new("java") && self.java_bin != Path::new("java.exe") {
            return Err(LunaError::Launch(format!(
                "Java executable not found: {}",
                self.java_bin.display()
            )));
        }

        let game_dir = self.profile.instance_dir(&self.base_dir);
        std::fs::create_dir_all(&game_dir)?;

        let sep = if cfg!(windows) { ";" } else { ":" };
        let cp = self
            .classpath
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(sep);

        let mut cmd = Command::new(&self.java_bin);
        cmd.current_dir(&game_dir);
        cmd.arg(format!("-Xmx{}M", self.profile.ram_mb));
        cmd.arg(format!("-Xms{}M", (self.profile.ram_mb / 2).max(512)));
        for arg in self.profile.jvm_args.split_whitespace() {
            cmd.arg(arg);
        }
        cmd.arg(format!("-Djava.library.path={}", self.natives_dir.display()));
        cmd.arg("-cp").arg(cp);
        cmd.arg(&self.main_class);
        cmd.arg("--username").arg(&self.account.username);
        cmd.arg("--version").arg(&self.profile.mc_version);
        cmd.arg("--gameDir").arg(&game_dir);
        cmd.arg("--assetsDir").arg(&self.assets_dir);
        cmd.arg("--assetIndex").arg(&self.asset_index);
        cmd.arg("--uuid").arg(&self.account.uuid);
        cmd.arg("--accessToken").arg(&self.account.access_token);
        cmd.arg("--userType").arg(&self.account.user_type);
        cmd.arg("--width").arg(self.profile.resolution_width.to_string());
        cmd.arg("--height").arg(self.profile.resolution_height.to_string());
        if self.profile.fullscreen {
            cmd.arg("--fullscreen");
        }
        Ok(cmd)
    }

    pub fn spawn(&self) -> LunaResult<Child> {
        let mut cmd = self.build_command()?;
        let child = cmd
            .spawn()
            .map_err(|e| LunaError::Launch(format!("Failed to start Minecraft process: {e}")))?;
        Ok(child)
    }
}
