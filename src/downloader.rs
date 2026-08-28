use crate::{
    drive,
    error::{AppError, Result},
};
use reqwest::blocking::Client;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

pub fn download(
    url: &str,
    destination: &Path,
    expected_sha256: &str,
    progress: impl Fn(u64, Option<u64>),
) -> Result<()> {
    let client = Client::builder()
        .cookie_store(true)
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()?;
    let request_url = if drive::extract_file_id(url).is_some() {
        drive::download_url(url)?
    } else {
        url.to_string()
    };
    let mut response = client.get(&request_url).send()?.error_for_status()?;
    if response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("text/html"))
    {
        let html = response.text()?;
        let token = drive::confirmation_token(&html).ok_or_else(|| {
            AppError::Message("Google Drive returned an HTML confirmation page".into())
        })?;
        let separator = if request_url.contains('?') { '&' } else { '?' };
        response = client
            .get(format!("{request_url}{separator}confirm={token}"))
            .send()?
            .error_for_status()?;
    }
    let total = response.content_length();
    let mut file = File::create(destination)?;
    let mut hash = Sha256::new();
    let mut done = 0;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = response.read(&mut buf)?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        hash.update(&buf[..n]);
        done += n as u64;
        progress(done, total);
    }
    let actual = format!("{:x}", hash.finalize());
    if !actual.eq_ignore_ascii_case(expected_sha256) {
        return Err(AppError::Message(format!(
            "SHA-256 mismatch: expected {expected_sha256}, got {actual}"
        )));
    }
    let mut probe = File::open(destination)?;
    let mut magic = [0u8; 2];
    probe.read_exact(&mut magic).map_err(AppError::Io)?;
    if &magic != b"PK" {
        return Err(AppError::Message("Downloaded file is not a ZIP archive (a Drive confirmation page may have been returned)".into()));
    }
    Ok(())
}
