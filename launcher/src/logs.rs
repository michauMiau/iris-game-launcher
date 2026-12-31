// Quick logs: one zip with the launcher log, per-game shim/achievements
// traces, Revive logs, and (optionally) the game's Player.log from
// AppData/LocalLow. The zip is written through a save dialog so the user
// picks where it lands instead of the app guessing a folder.
#![cfg_attr(target_os = "windows", allow(unused_imports))]

use crate::App;
use eframe::egui;
use std::path::{Path, PathBuf};

#[cfg(not(target_os = "windows"))]
fn folder_name(name: &str) -> String {
    name.split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(|part| part.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("-")
}

/// Bounded recursive search for a file by exact name.
pub fn find_named(root: &Path, depth: usize, name: &str, out: &mut Vec<PathBuf>) {
    if depth == 0 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(root) else {
        return;
    };
    let mut dirs = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.is_file() && p.file_name().map(|n| n == name).unwrap_or(false) {
            out.push(p);
        } else if p.is_dir() {
            dirs.push(p);
        }
    }
    for d in dirs {
        find_named(&d, depth - 1, name, out);
    }
}

/// Logs that exist right now: launcher log, shim/achievements traces beside
/// each game exe, Revive logs, and optionally Player.log from AppData.
pub fn collect_logs(app: &App, include_game: bool) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    if let Some(p) = crate::auth::log_path() {
        let path = PathBuf::from(p);
        if path.is_file() {
            out.push(("iris-launcher.log".into(), path));
        }
    }
    let tools = app.data_root().join("tools");
    let mut revive_logs = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&tools) {
        for e in rd.flatten() {
            let p = e.path();
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if p.is_file() && name.to_ascii_lowercase().contains("revive") && name.ends_with(".log") {
                revive_logs.push(p);
            }
        }
    }
    for g in &app.store.apps {
        if g.install_dir.is_empty() {
            continue;
        }
        let dir = PathBuf::from(&g.install_dir);
        for name in [
            "iris-shim-trace.log",
            "iris-ovrplugin-trace.log",
            "iris-achievements.log",
            "loaddll.log",
        ] {
            let p = dir.join(name);
            if p.is_file() {
                out.push((format!("{}/{name}", g.name), p));
            }
        }
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                if p.is_file() && name.to_ascii_lowercase().contains("revive") && name.ends_with(".log") {
                    revive_logs.push(p);
                }
            }
        }
        if include_game {
            #[cfg(target_os = "windows")]
            {
                if let Ok(low) = std::env::var("LOCALAPPDATA") {
                    let mut found = Vec::new();
                    find_named(&PathBuf::from(low).join("LocalLow"), 6, "Player.log", &mut found);
                    for p in found {
                        out.push((format!("{}/Player.log", g.name), p));
                    }
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                let prefix = crate::game_prefix_root(&app.config.prefix_dir).join(folder_name(&g.name));
                for users in [
                    prefix.join("pfx").join("drive_c").join("users"),
                    prefix.join("drive_c").join("users"),
                ] {
                    if let Ok(rd) = std::fs::read_dir(users) {
                        for e in rd.flatten() {
                            let low = e.path().join("AppData").join("LocalLow");
                            let mut found = Vec::new();
                            find_named(&low, 6, "Player.log", &mut found);
                            for p in found {
                                out.push((format!("{}/Player.log", g.name), p));
                            }
                        }
                    }
                }
            }
        }
    }
    for p in revive_logs {
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        out.push((format!("revive/{name}"), p));
    }
    out
}

/// Pure zip writer, separated from the dialog so it is unit-testable.
pub fn write_zip_to(path: &Path, files: &[(String, PathBuf)]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("create: {e}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::FileOptions::<()>::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, src) in files {
        zip.start_file(name.clone(), options).map_err(|e| format!("zip entry: {e}"))?;
        let data = std::fs::read(src).map_err(|e| format!("read {}: {e}", src.display()))?;
        std::io::Write::write_all(&mut zip, &data).map_err(|e| format!("write: {e}"))?;
    }
    zip.finish().map_err(|e| format!("finish: {e}"))?;
    Ok(())
}

/// Write the collected logs into one zip through a plain save dialog: no
/// hardcoded folder, the user picks the destination in the dialog.
pub fn write_zip(app: &mut App, files: Vec<(String, PathBuf)>) {
    if files.is_empty() {
        app.status = "no logs found to zip".into();
        return;
    }
    let Some(path) = rfd::FileDialog::new()
        .set_file_name("iris-logs.zip")
        .save_file()
    else {
        return;
    };
    let result = write_zip_to(&path, &files);
    app.status = match result {
        Ok(()) => format!("quick logs zip written: {}", path.display()),
        Err(e) => e,
    };
    crate::auth::log_line(&format!("quick logs: {} file(s) -> {}", files.len(), path.display()));
}

/// The quick logs popup, kept here so main.rs stays modular.
pub fn draw_quick_logs(app: &mut App, ui: &mut egui::Ui) {
    egui::Window::new("Quick logs")
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ui, |ui| {
            ui.label("Zip with the launcher log, shim traces and Revive logs.");
            ui.checkbox(&mut app.logs_include_game, "Also include game logs (Player.log from AppData/LocalLow)");
            if ui.button("Generate zip…").clicked() {
                let files = collect_logs(app, app.logs_include_game);
                write_zip(app, files);
                app.quick_logs_popup = false;
            }
            if ui.button("Close").clicked() {
                app.quick_logs_popup = false;
            }
        });
}
