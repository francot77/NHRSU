use crate::{
    assetto, downloader, installer,
    manifest::{self, Semver},
    storage,
};
use eframe::egui;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
};
enum Event {
    Progress(u64, Option<u64>),
    Done(Result<String, String>),
}
pub struct UpdaterApp {
    asset_root: String,
    status: String,
    progress: f32,
    rx: Option<Receiver<Event>>,
}
impl UpdaterApp {
    pub fn new(_: &eframe::CreationContext<'_>) -> Self {
        Self {
            asset_root: assetto::resolve_startup_path(storage::load_config(), assetto::detect)
                .map(|p| p.to_string_lossy().into())
                .unwrap_or_default(),
            status: "Ready".into(),
            progress: 0.0,
            rx: None,
        }
    }
    fn start(&mut self) {
        let root = PathBuf::from(self.asset_root.clone());
        let (send, recv) = mpsc::channel();
        self.rx = Some(recv);
        self.status = "Working…".into();
        thread::spawn(move || {
            log::info!("Starting NHRacing skin update");
            let result = (|| {
                let skins = assetto::validate(&root).map_err(|e| e.to_string())?;
                let text = reqwest::blocking::get(manifest::MANIFEST_URL)
                    .map_err(|e| e.to_string())?
                    .error_for_status()
                    .map_err(|e| e.to_string())?
                    .text()
                    .map_err(|e| e.to_string())?;
                let m = manifest::parse_and_validate(&text).map_err(|e| e.to_string())?;
                let old = storage::load(&skins).map_err(|e| e.to_string())?;
                if old
                    .version
                    .parse::<Semver>()
                    .ok()
                    .is_some_and(|v| m.version.parse::<Semver>().unwrap() <= v)
                {
                    return Ok("Already up to date".into());
                }
                let tmp = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
                downloader::download(&m.download, tmp.path(), &m.sha256, |a, b| {
                    let _ = send.send(Event::Progress(a, b));
                })
                .map_err(|e| e.to_string())?;
                installer::install(tmp.path(), &skins, &m.version).map_err(|e| e.to_string())?;
                Ok(format!("Updated to {}", m.version))
            })();
            if let Err(ref error) = result {
                log::error!("NHRacing skin update failed: {error}");
            }
            let _ = send.send(Event::Done(result));
        });
    }
}
impl eframe::App for UpdaterApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(rx) = &self.rx {
            while let Ok(e) = rx.try_recv() {
                match e {
                    Event::Progress(n, total) => {
                        self.progress = total.map(|t| n as f32 / t as f32).unwrap_or(0.5)
                    }
                    Event::Done(r) => {
                        self.status = r.unwrap_or_else(|e| e);
                        self.progress = 1.0;
                    }
                }
            }
            ctx.request_repaint();
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("NHRacing Skin Updater");
            ui.label("Assetto Corsa installation");
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.asset_root);
                if ui.button("Browse…").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        if assetto::validate(&p).is_ok() {
                            self.asset_root = p.to_string_lossy().into();
                            let _ = storage::save_config(&p);
                            self.status = "Folder selected".into();
                        } else {
                            self.status =
                                "That folder does not contain content/cars/bmw_m3_gt2".into();
                        }
                    }
                }
            });
            if ui.button("Check and install update").clicked() {
                self.start();
            }
            ui.add(egui::ProgressBar::new(self.progress).show_percentage());
            ui.label(&self.status);
        });
    }
}
