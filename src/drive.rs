use crate::error::{AppError, Result};
use url::Url;

pub fn extract_file_id(input: &str) -> Option<String> {
    let u = Url::parse(input).ok()?;
    let host = u.host_str()?;
    if !matches!(host, "drive.google.com" | "docs.google.com") {
        return None;
    }
    if let Some((_, id)) = u.query_pairs().find(|(k, _)| k == "id" || k == "fileId") {
        if !id.is_empty() {
            return Some(id.into_owned());
        }
    }
    let parts: Vec<_> = u.path_segments()?.collect();
    parts
        .windows(2)
        .find(|p| p[0] == "d")
        .map(|p| p[1].to_string())
        .or_else(|| {
            parts
                .iter()
                .find(|p| {
                    p.len() > 20
                        && p.chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                })
                .map(|p| (*p).to_string())
        })
}
pub fn download_url(input: &str) -> Result<String> {
    let id = extract_file_id(input)
        .ok_or_else(|| AppError::Message("Could not find a Google Drive file ID".into()))?;
    Ok(format!(
        "https://drive.usercontent.google.com/download?id={id}&export=download&confirm=t"
    ))
}
pub fn confirmation_token(html: &str) -> Option<String> {
    let marker = "confirm=";
    let start = html.find(marker)? + marker.len();
    let value = html[start..].split(['&', '"', '\'']).next()?.trim();
    (!value.is_empty() && value != "t").then(|| value.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extracts_drive_ids() {
        assert_eq!(
            extract_file_id("https://drive.google.com/file/d/abc-123_X/view"),
            Some("abc-123_X".into())
        );
        assert_eq!(
            extract_file_id("https://drive.google.com/uc?id=hello"),
            Some("hello".into())
        );
    }

    #[test]
    fn does_not_treat_direct_urls_as_drive_links() {
        assert_eq!(
            extract_file_id("https://downloads.example.com/a-very-long-package-name.zip"),
            None
        );
    }
    #[test]
    fn extracts_confirmation_token() {
        assert_eq!(
            confirmation_token("<form action='/download?confirm=abc123'>"),
            Some("abc123".into())
        );
    }
}
