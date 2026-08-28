mod app;
mod assetto;
mod downloader;
mod drive;
mod error;
mod installer;
mod manifest;
mod storage;

fn main() -> eframe::Result {
    env_logger::init();
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "NHRacing Skin Updater",
        options,
        Box::new(|cc| Ok(Box::new(app::UpdaterApp::new(cc)))),
    )
}
