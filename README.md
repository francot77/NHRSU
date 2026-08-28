# NHRacing Skin Updater

Native Windows MVP for safely updating NHRacing skins in Assetto Corsa.

## Build and run

Install the stable Rust toolchain, then run:

```text
cargo fmt
cargo test
cargo build --release
cargo run --release
```

The release binary is `target/release/nhracing-skin-updater.exe`.

## Manifest URL

The executable fetches the root `manifest.json` from the configured raw GitHub endpoint at startup. Commit this root file to the GitHub repository served by `MANIFEST_URL`: `https://raw.githubusercontent.com/NHORacing/nho-skins/main/manifest.json` (configured in `src/manifest.rs:5`). The manifest's `download` value selects the Google Drive ZIP to install.

The strongly typed manifest accepts exactly these required JSON fields:

```json
{
  "version": "1.0.0",
  "download": "https://drive.google.com/file/d/FILE_ID/view",
  "sha256": "64 lowercase or uppercase hexadecimal characters",
  "changelog": "Initial release"
}
```

Unknown fields, including the legacy `download_url`, are rejected. Downloads may be direct ZIP URLs or Google Drive sharing URLs.

The updater stages and validates the complete ZIP before installation, records its owned files in `.nhracing-managed.json` as `{ "version": "...", "files": ["relative/path"] }`, and only removes validated files previously recorded there.
