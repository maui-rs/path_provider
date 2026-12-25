use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::path::PathBuf;
#[cfg(windows)]
fn known(id: &str) -> Result<Option<PathBuf>> {
    use windows::{
        Win32::{
            System::Com::CoTaskMemFree,
            UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath},
        },
        core::GUID,
    };
    let id = GUID::from_u128(u128::from_str_radix(&id.replace(['-', '{', '}'], ""), 16)?);
    // SAFETY: the GUID is valid and the COM string is copied and released exactly once.
    unsafe {
        let p = match SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) {
            Ok(p) => p,
            Err(e) if !matches!(e.code().0 as u32, 0x80070057 | 0x80004005) => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let path = p.to_string();
        CoTaskMemFree(Some(p.0.cast()));
        Ok(Some(path?.into()))
    }
}
pub async fn invoke(r: Value) -> Result<Value> {
    let scope = r["scope"].as_str().context("missing app scope")?;
    let owned = |base: Option<PathBuf>| -> Result<Option<PathBuf>> {
        let dir = base.context("missing user home")?.join(scope);
        std::fs::create_dir_all(&dir)?;
        Ok(Some(dir))
    };
    let path = match r["kind"].as_str().unwrap_or_default() {
        "documents" => dirs::document_dir().or_else(dirs::home_dir),
        "downloads" => dirs::download_dir(),
        "support" => owned(dirs::data_dir())?,
        "cache" => owned(dirs::cache_dir())?,
        "temporary" => Some(std::env::temp_dir()),
        #[cfg(windows)]
        "knownFolder" => known(r["arg"].as_str().context("missing GUID")?)?,
        _ => bail!("directory unsupported on this platform"),
    };
    Ok(json!(path.into_iter().collect::<Vec<_>>()))
}
