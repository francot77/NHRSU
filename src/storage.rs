use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
const FILE: &str = ".nhracing-managed.json";
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Managed {
    pub version: String,
    pub files: Vec<String>,
}
pub fn load(root: &Path) -> Result<Managed> {
    let p = root.join(FILE);
    if !p.exists() {
        return Ok(Managed::default());
    }
    Ok(serde_json::from_str(&fs::read_to_string(p)?)?)
}
pub fn save(root: &Path, value: &Managed) -> Result<()> {
    fs::write(root.join(FILE), serde_json::to_string_pretty(value)?)?;
    Ok(())
}
pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("NHRacing Skin Updater")
        .join("config.json")
}
pub fn load_config() -> Option<PathBuf> {
    let p = config_path();
    serde_json::from_str::<PathBuf>(&fs::read_to_string(p).ok()?).ok()
}
pub fn save_config(root: &Path) -> Result<()> {
    let p = config_path();
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(p, serde_json::to_string(root)?)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_storage_is_empty() {
        let d = tempfile::tempdir().unwrap();
        assert!(load(d.path()).unwrap().files.is_empty());
    }
}
