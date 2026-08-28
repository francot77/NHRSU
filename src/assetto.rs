use crate::error::{AppError, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn detect() -> Option<PathBuf> {
    let standard = PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\assettocorsa");
    if is_valid_install(&standard) {
        return Some(standard);
    }

    let steam_roots = steam_install_roots();
    for steam_root in &steam_roots {
        let direct = steam_root.join("steamapps/common/assettocorsa");
        if is_valid_install(&direct) {
            return Some(direct);
        }

        for manifest in [
            steam_root.join("steamapps/libraryfolders.vdf"),
            steam_root.join("config/libraryfolders.vdf"),
        ] {
            for library in parse_library_folders(&manifest) {
                let install = library.join("steamapps/common/assettocorsa");
                if is_valid_install(&install) {
                    return Some(install);
                }
            }
        }
    }

    // Retain the previous user-directory fallback for non-Steam installations.
    [
        dirs::home_dir().map(|p| p.join("Documents/Assetto Corsa")),
        dirs::document_dir().map(|p| p.join("Assetto Corsa")),
    ]
    .into_iter()
    .flatten()
    .find(|p| is_valid_install(p))
}

pub fn resolve_startup_path<F>(persisted: Option<PathBuf>, detect: F) -> Option<PathBuf>
where
    F: FnOnce() -> Option<PathBuf>,
{
    persisted
        .filter(|path| validate(path).is_ok())
        .or_else(|| detect().filter(|path| validate(path).is_ok()))
}

fn steam_install_roots() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::{enums::*, RegKey};

        let mut roots = Vec::new();
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            let root = RegKey::predef(hive);
            for key_path in [
                "Software\\Valve\\Steam",
                "Software\\WOW6432Node\\Valve\\Steam",
            ] {
                if let Ok(key) = root.open_subkey(key_path) {
                    for value_name in ["SteamPath", "InstallPath"] {
                        if let Ok(path) = key.get_value::<String, _>(value_name) {
                            let path = PathBuf::from(path);
                            if !roots.contains(&path) {
                                roots.push(path);
                            }
                        }
                    }
                }
            }
        }
        return roots;
    }

    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

fn is_valid_install(root: &Path) -> bool {
    root.join("content/cars/bmw_m3_gt2").is_dir()
}

pub fn validate(root: &Path) -> Result<PathBuf> {
    let car = root.join("content/cars/bmw_m3_gt2");
    if !car.is_dir() {
        return Err(AppError::Message(
            "Select the Assetto Corsa installation containing content/cars/bmw_m3_gt2".into(),
        ));
    }
    Ok(car.join("skins"))
}

pub fn parse_library_folders(path: &Path) -> Vec<PathBuf> {
    let Ok(s) = fs::read_to_string(path) else {
        return vec![];
    };
    parse_library_folder_paths(&s)
}

pub fn parse_library_folder_paths(input: &str) -> Vec<PathBuf> {
    input
        .lines()
        .filter_map(|line| {
            let mut fields = line.match_indices('"').map(|(i, _)| i);
            let key_start = fields.next()? + 1;
            let key_end = fields.next()?;
            if &line[key_start..key_end] != "path" {
                return None;
            }
            let value_start = fields.next()? + 1;
            let value_end = fields.next()?;
            Some(PathBuf::from(
                line[value_start..value_end].replace("\\\\", "\\"),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vdf_library_paths() {
        assert_eq!(
            parse_library_folder_paths(r#"    "path"    "D:\\SteamLibrary""#),
            vec![PathBuf::from("D:\\SteamLibrary")]
        );
    }

    #[test]
    fn validates_required_car_and_returns_its_skins_directory() {
        let d = tempfile::tempdir().unwrap();
        let car = d.path().join("content/cars/bmw_m3_gt2");
        fs::create_dir_all(car.join("skins")).unwrap();

        assert_eq!(validate(d.path()).unwrap(), car.join("skins"));
        assert!(validate(&d.path().join("content/cars")).is_err());
    }

    #[test]
    fn invalid_persisted_path_falls_back_to_detection() {
        let d = tempfile::tempdir().unwrap();
        let car = d.path().join("content/cars/bmw_m3_gt2");
        fs::create_dir_all(car.join("skins")).unwrap();
        let persisted = d.path().join("missing-install");

        assert_eq!(
            resolve_startup_path(Some(persisted), || Some(d.path().to_path_buf())),
            Some(d.path().to_path_buf())
        );
    }
}
