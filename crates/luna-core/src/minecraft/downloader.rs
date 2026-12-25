use crate::error::{LunaError, LunaResult};
use futures_util::StreamExt;
use sha1::{Digest as Sha1Digest, Sha1};
use sha2::Sha256;
use std::path::Path;
use tokio::io::AsyncWriteExt;

pub fn sha1_file(path: &Path) -> LunaResult<String> {
    let bytes = std::fs::read(path)?;
    let mut hasher = Sha1::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

pub fn sha256_file(path: &Path) -> LunaResult<String> {
    let bytes = std::fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

pub async fn download_verified_file(
    url: &str,
    dest: &Path,
    expected_sha1: Option<&str>,
    expected_sha256: Option<&str>,
) -> LunaResult<()> {
    if dest.exists() {
        if let Some(sha) = expected_sha1 {
            if sha1_file(dest)?.eq_ignore_ascii_case(sha) {
                return Ok(());
            }
        } else if let Some(sha) = expected_sha256 {
            if sha256_file(dest)?.eq_ignore_ascii_case(sha) {
                return Ok(());
            }
        }
    }

    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let client = reqwest::Client::builder()
        .user_agent("LunaClient/0.1.0")
        .build()?;
    let resp = client.get(url).send().await?.error_for_status()?;
    let mut stream = resp.bytes_stream();

    let tmp_path = dest.with_extension("part");
    let mut file = tokio::fs::File::create(&tmp_path).await?;
    while let Some(chunk) = stream.next().await {
        let data = chunk?;
        file.write_all(&data).await?;
    }
    file.flush().await?;
    drop(file);

    if let Some(expected) = expected_sha1 {
        let actual = sha1_file(&tmp_path)?;
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            return Err(LunaError::ChecksumMismatch {
                file: dest.display().to_string(),
                expected: expected.to_string(),
                actual,
            });
        }
    }

    if let Some(expected) = expected_sha256 {
        let actual = sha256_file(&tmp_path)?;
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            return Err(LunaError::ChecksumMismatch {
                file: dest.display().to_string(),
                expected: expected.to_string(),
                actual,
            });
        }
    }

    tokio::fs::rename(&tmp_path, dest).await?;
    Ok(())
}
