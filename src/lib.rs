//! Application-scoped storage and user directories.
mod bridge;
#[cfg(any(
    target_os = "windows",
    target_os = "freebsd",
    all(target_os = "linux", not(target_env = "ohos"))
))]
mod desktop;

use anyhow::{Context, Result, ensure};
use maui_plugin::Services;
use serde::Serialize;
use std::{path::PathBuf, rc::Rc};

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Storage {
    Music,
    Podcasts,
    Ringtones,
    Alarms,
    Notifications,
    Pictures,
    Movies,
    Downloads,
    Dcim,
    Documents,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "arg", rename_all = "camelCase")]
pub enum Directory<'a> {
    Documents,
    Support,
    Cache,
    Temporary,
    Downloads,
    Library,
    AppGroup(&'a str),
    External,
    ExternalFiles(Option<Storage>),
    ExternalCache,
    KnownFolder(&'a str),
}
/// Windows accepts any Known Folder GUID. The SDK exposes additional constants
/// in `windows::Win32::UI::Shell` on Windows.
#[cfg(target_os = "windows")]
pub use windows::Win32::UI::Shell as known_folders;

#[derive(Clone)]
pub struct PathProvider {
    host: bridge::Bridge,
    scope: String,
}
impl PathProvider {
    /// Override the executable-derived scope for desktop data and cache folders.
    pub fn scoped(&self, id: &str) -> Result<Self> {
        ensure!(
            !matches!(id, "" | "." | "..")
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)),
            "invalid application identifier"
        );
        Ok(Self {
            host: self.host.clone(),
            scope: id.into(),
        })
    }
    pub async fn directories(&self, dir: Directory<'_>) -> Result<Vec<PathBuf>> {
        if let Directory::KnownFolder(id) = dir {
            validate_guid(id)?;
        }
        if let Directory::AppGroup(group) = dir {
            ensure!(!group.trim().is_empty(), "empty group identifier");
        }
        let mut request = serde_json::to_value(dir)?;
        request["scope"] = self.scope.clone().into();
        let paths: Vec<PathBuf> = serde_json::from_value(self.host.call(request).await?)?;
        ensure!(
            paths.iter().all(|p| !p.as_os_str().is_empty()),
            "empty directory returned by host"
        );
        Ok(paths)
    }
    pub async fn find(&self, dir: Directory<'_>) -> Result<Option<PathBuf>> {
        Ok(self.directories(dir).await?.into_iter().next())
    }
    pub async fn require(&self, dir: Directory<'_>) -> Result<PathBuf> {
        self.find(dir)
            .await?
            .with_context(|| format!("missing {dir:?} directory"))
    }
    pub async fn documents(&self) -> Result<PathBuf> {
        self.require(Directory::Documents).await
    }
    pub async fn support(&self) -> Result<PathBuf> {
        self.require(Directory::Support).await
    }
    pub async fn cache(&self) -> Result<PathBuf> {
        self.require(Directory::Cache).await
    }
    pub async fn temporary(&self) -> Result<PathBuf> {
        self.require(Directory::Temporary).await
    }
    pub async fn downloads(&self) -> Result<Option<PathBuf>> {
        self.find(Directory::Downloads).await
    }
}
fn validate_guid(s: &str) -> Result<()> {
    let s = s
        .strip_prefix('{')
        .and_then(|id| id.strip_suffix('}'))
        .unwrap_or(s);
    ensure!(
        s.len() == 36
            && s.bytes()
                .enumerate()
                .all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) {
                    b == b'-'
                } else {
                    b.is_ascii_hexdigit()
                }),
        "invalid known folder GUID"
    );
    Ok(())
}
pub fn register(services: &mut Services) -> Result<(), &'static str> {
    let scope = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "app".into());
    let provider = PathProvider {
        host: bridge::Bridge::new(services)?,
        scope,
    };
    services
        .register(Rc::new(provider))
        .map_err(|_| "duplicate PathProvider")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_and_groups() {
        assert!(validate_guid("{FDD39AD0-238F-46AF-ADB4-6C85480369C7}").is_ok());
        assert!(validate_guid("FDD39AD0-238F-46AF-ADB4-6C85480369C7}").is_err());
        let mut s = Services::default();
        register(&mut s).unwrap();
        assert!(register(&mut s).is_err());
        let p = s.get::<PathProvider>().unwrap();
        assert!(p.scoped("../other").is_err());
        let t = futures_lite::future::block_on(p.temporary()).unwrap();
        assert!(t.is_dir() && t.is_absolute());
    }
}
