use crate::error::{AppError, Result};
use serde::Deserialize;

/// The raw GitHub manifest fetched at startup.
pub const MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/NHORacing/nho-skins/main/manifest.json";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub version: String,
    pub download: String,
    pub sha256: String,
    pub changelog: String,
}

impl Manifest {
    pub fn validate(&self) -> Result<()> {
        if self.version.parse::<Semver>().is_err() {
            return Err(AppError::Message(
                "Manifest version is not valid semver".into(),
            ));
        }
        if !(self.download.starts_with("https://") || self.download.starts_with("http://")) {
            return Err(AppError::Message(
                "Manifest download URL must use HTTP(S)".into(),
            ));
        }
        if self.sha256.len() != 64 || !self.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(AppError::Message(
                "Manifest SHA-256 must be 64 hexadecimal characters".into(),
            ));
        }
        if self.changelog.trim().is_empty() {
            return Err(AppError::Message("Manifest changelog is empty".into()));
        }
        Ok(())
    }
}
pub fn parse_and_validate(input: &str) -> Result<Manifest> {
    let m: Manifest = serde_json::from_str(input)?;
    m.validate()?;
    Ok(m)
}

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Semver(pub u64, pub u64, pub u64);
impl std::str::FromStr for Semver {
    type Err = ();
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let s = s.split(['-', '+']).next().ok_or(())?;
        let p: Vec<_> = s.split('.').collect();
        if p.len() != 3 {
            return Err(());
        }
        Ok(Self(
            p[0].parse().map_err(|_| ())?,
            p[1].parse().map_err(|_| ())?,
            p[2].parse().map_err(|_| ())?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semver_orders() {
        assert!("1.2.0".parse::<Semver>().unwrap() > "1.1.9".parse().unwrap());
    }
    #[test]
    fn manifest_is_strict() {
        let x = r#"{"version":"1.0.0","download":"https://x/a.zip","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","changelog":"Initial release"}"#;
        assert!(parse_and_validate(x).is_ok());
    }
    #[test]
    fn legacy_or_unknown_fields_are_rejected() {
        let x = r#"{"version":"1.0.0","download_url":"https://x/a.zip","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","changelog":"Initial release"}"#;
        assert!(parse_and_validate(x).is_err());
    }

    #[test]
    fn changelog_is_required() {
        let x = r#"{"version":"1.0.0","download":"https://x/a.zip","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#;
        assert!(parse_and_validate(x).is_err());
    }
}
