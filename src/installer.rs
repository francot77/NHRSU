use crate::{
    error::{AppError, Result},
    storage::{self, Managed},
};
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};
use tempfile::TempDir;
use zip::ZipArchive;
pub fn validate_zip_paths<R: io::Read + io::Seek>(archive: &mut ZipArchive<R>) -> Result<()> {
    for i in 0..archive.len() {
        let name = archive.by_index(i)?.name().replace('\\', "/");
        let p = Path::new(&name);
        if p.is_absolute()
            || p.components().any(|c| {
                matches!(
                    c,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            })
            || name.is_empty()
        {
            return Err(AppError::Message(format!("Unsafe ZIP path: {name}")));
        }
        if archive
            .by_index(i)?
            .unix_mode()
            .map(|m| m & 0o170000 == 0o120000)
            .unwrap_or(false)
        {
            return Err(AppError::Message("ZIP symlinks are not allowed".into()));
        }
    }
    Ok(())
}
pub fn install(zip_path: &Path, skins: &Path, version: &str) -> Result<()> {
    let stage = TempDir::new()?;
    let file = fs::File::open(zip_path)?;
    let mut archive = ZipArchive::new(file)?;
    validate_zip_paths(&mut archive)?;
    let mut files = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let rel = PathBuf::from(entry.name().replace('\\', "/"));
        let out = stage.path().join(&rel);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?
        }
        let mut f = fs::File::create(&out)?;
        io::copy(&mut entry, &mut f)?;
        files.push(rel.to_string_lossy().replace('\\', "/"));
    }
    let old = storage::load(skins)?;
    for old_file in old.files {
        let old_path = Path::new(&old_file);
        if old_file.is_empty()
            || old_path.is_absolute()
            || old_path.components().any(|c| {
                matches!(
                    c,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            })
        {
            return Err(AppError::Message(format!(
                "Unsafe managed path: {old_file}"
            )));
        }
        if !files.contains(&old_file) {
            let p = skins.join(&old_file);
            if p.is_file() {
                fs::remove_file(p)?;
            }
        }
    }
    for rel in &files {
        let src = stage.path().join(rel);
        let dst = skins.join(rel);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?
        }
        fs::copy(src, dst)?;
    }
    storage::save(
        skins,
        &Managed {
            version: version.into(),
            files,
        },
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_traversal() {
        let mut b = std::io::Cursor::new(Vec::new());
        let mut w = zip::ZipWriter::new(&mut b);
        w.start_file("../bad.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        use std::io::Write;
        w.write_all(b"x").unwrap();
        w.finish().unwrap();
        b.set_position(0);
        let mut a = ZipArchive::new(b).unwrap();
        assert!(validate_zip_paths(&mut a).is_err());
    }
    #[test]
    fn removes_only_previous_managed_files() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("old.png"), b"old").unwrap();
        fs::write(dir.path().join("user.txt"), b"keep").unwrap();
        storage::save(
            dir.path(),
            &Managed {
                version: "1.0.0".into(),
                files: vec!["old.png".into()],
            },
        )
        .unwrap();
        let zip_path = dir.path().join("package.zip");
        let file = fs::File::create(&zip_path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        writer
            .start_file("new.png", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"new").unwrap();
        writer.finish().unwrap();
        install(&zip_path, dir.path(), "2.0.0").unwrap();
        assert!(!dir.path().join("old.png").exists());
        assert!(dir.path().join("user.txt").exists());
        assert!(dir.path().join("new.png").exists());
    }
}
