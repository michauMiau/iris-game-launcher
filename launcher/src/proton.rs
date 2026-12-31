// Proton download machinery lives here, not in main.rs. Unpacks the chosen
// GE-Proton release into Steam's compatibilitytools.d (when Steam is present
// and the picker targets Steam) or into the app's own proton dir. All status
// strings come from the i18n tables.
#![cfg_attr(target_os = "windows", allow(unused_imports))]

use crate::fetcher;
use crate::i18n;
#[cfg(not(target_os = "windows"))]
use crate::steam_compat_dir;
#[cfg(not(target_os = "windows"))]
use crate::steam_present;
use crate::tr;
use crate::App;
#[cfg(not(target_os = "windows"))]
use eframe::egui;
#[cfg(not(target_os = "windows"))]
use std::path::{Path, PathBuf};

/// Download the picked Proton release (threaded: synchronous HTTP would
/// freeze the window). Returns false when there was nothing to install yet.
#[cfg(not(target_os = "windows"))]
pub fn download(app: &mut App) -> bool {
    let Some((tag, name, url)) = app.proton_releases.get(app.proton_pick).cloned() else {
        app.status = tr(&app.config, "proton_pick_first");
        return false;
    };
    if app.install_inflight {
        app.status = tr(&app.config, "installer_busy");
        return false;
    }
    let dest = if app.proton_to_steam && steam_present() {
        steam_compat_dir()
    } else {
        if app.proton_to_steam {
            app.status = tr(&app.config, "proton_no_steam");
        }
        app.data_root().join("proton")
    };
    app.install_inflight = true;
    app.dl_inflight = true;
    app.dl_key.clear();
    app.dl_label = format!("Proton {tag}");
    app.dl_stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    *app.dl_progress.lock().unwrap() = (0, 0, 0, 0);
    let size = tr(&app.config, "proton_size");
    app.status = i18n::fill(
        tr(&app.config, "install_tool_x").as_str(),
        &[("tag", &tag), ("size", size.as_str())],
    );
    crate::auth::log_line(&format!("proton install: {tag} -> {}", dest.display()));
    let slot = app.install_slot.clone();
    let repaint = app.ctx.clone();
    let prog = app.dl_progress.clone();
    let stop = app.dl_stop.clone();
    let dest_for_thread = dest.clone();
    std::thread::spawn(move || {
        let res = fetcher::install_release(&url, &dest_for_thread, &prog, &stop)
            .map(|_| stabilize(&dest_for_thread));
        *slot.lock().unwrap() =
            Some(res.map(|msg| format!("{name} unpacked into {}", dest_for_thread.display()) + &msg));
        if let Some(c) = repaint {
            c.request_repaint();
        }
    });
    true
}

/// Stable install name: GE-Proton releases unpack into a versioned folder
/// (GE-Proton10-33), which forces every game to be re-picked when a new
/// release lands. Rename the fresh folder to a fixed name and drop the old
/// versioned folders so nothing is left for manual cleanup.
#[cfg(not(target_os = "windows"))]
pub fn stabilize(dest: &Path) -> String {
    let mut versioned: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dest) {
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("GE-Proton") {
                versioned.push(p);
            }
        }
    }
    let stable = dest.join("proton-ge");
    if stable.is_dir() {
        std::fs::remove_dir_all(&stable).ok();
    }
    // read_dir order is not deterministic: pick the freshest unpacked
    // folder by modification time, not whichever entry came first.
    versioned.sort_by_key(|p| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .map(|t| t.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0))
            .unwrap_or(0)
    });
    versioned.reverse();
    let Some(fresh) = versioned.first().cloned() else {
        return "no GE-Proton folder found after unpack".into();
    };
    if std::fs::rename(&fresh, &stable).is_err() {
        return format!("could not rename {} to proton-ge", fresh.display());
    }
    let mut removed = 0;
    for old in versioned.into_iter().skip(1) {
        if std::fs::remove_dir_all(&old).is_ok() {
            removed += 1;
            crate::auth::log_line(&format!("proton: removed old versioned folder {}", old.display()));
        }
    }
    format!(" (stable name proton-ge; {removed} old versioned folder(s) removed)")
}

/// Pure selection of Proton folders to remove, so the dialog's choices are
/// unit-testable: only explicitly picked kinds are returned.
#[cfg(not(target_os = "windows"))]
pub fn select_proton_targets(dest: &Path, stable: bool, versioned: bool) -> Vec<PathBuf> {
    let mut targets: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dest) {
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            let picked = (stable && name == "proton-ge") || (versioned && name.starts_with("GE-Proton"));
            if picked {
                targets.push(p);
            }
        }
    }
    targets
}

/// Remove installed Proton tools, but only what the user explicitly picked
/// in the removal dialog: locations (launcher folder / Steam
/// compatibilitytools.d) and folder kinds (stable proton-ge / versioned
/// GE-Proton*). Nothing else is touched.
#[cfg(not(target_os = "windows"))]
pub fn remove_installed(
    app: &mut App,
    launcher: bool,
    steam: bool,
    stable: bool,
    versioned: bool,
) {
    if !launcher && !steam {
        app.status = "no removal location selected".into();
        return;
    }
    if !stable && !versioned {
        app.status = "no folder kind selected".into();
        return;
    }
    let mut dests: Vec<PathBuf> = Vec::new();
    if launcher {
        dests.push(app.data_root().join("proton"));
    }
    if steam && steam_present() {
        dests.push(steam_compat_dir());
    }
    let mut removed = 0;
    for dest in &dests {
        for t in select_proton_targets(dest, stable, versioned) {
            if std::fs::remove_dir_all(&t).is_ok() {
                removed += 1;
                crate::auth::log_line(&format!("proton: removed installed tool {}", t.display()));
            }
        }
    }
    app.status = if removed == 0 {
        "no selected Proton folder found to remove".into()
    } else {
        format!("removed {removed} selected Proton folder(s)")
    };
}

/// Removal dialog: the user chooses exactly which folders go away.
#[cfg(not(target_os = "windows"))]
pub fn draw_remove_popup(app: &mut App, ui: &mut egui::Ui) {
    egui::Window::new("Remove Proton")
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ui, |ui| {
            ui.label("Pick what to remove — nothing else is deleted.");
            ui.checkbox(&mut app.proton_remove_launcher, "launcher proton folder");
            ui.checkbox(&mut app.proton_remove_steam, "Steam compatibilitytools.d");
            ui.checkbox(&mut app.proton_remove_stable, "stable proton-ge folder");
            ui.checkbox(&mut app.proton_remove_versioned, "versioned GE-Proton* folders");
            if ui.button("Remove selected").clicked() {
                remove_installed(
                    app,
                    app.proton_remove_launcher,
                    app.proton_remove_steam,
                    app.proton_remove_stable,
                    app.proton_remove_versioned,
                );
                app.proton_remove_popup = false;
            }
            if ui.button("Cancel").clicked() {
                app.proton_remove_popup = false;
            }
        });
}

/// The Proton version popup, kept here so main.rs stays modular.
#[cfg(not(target_os = "windows"))]
pub fn draw_popup(app: &mut App, ui: &mut egui::Ui) {
    egui::Window::new("Proton version")
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ui, |ui| {
            if app.proton_releases.is_empty() {
                ui.label(tr(&app.config, "proton_release_loading"));
            } else {
                let picked = app
                    .proton_releases
                    .get(app.proton_pick)
                    .map(|(tag, asset, _)| format!("{tag} ({asset})"))
                    .unwrap_or_else(|| tr(&app.config, "proton_pick_version"));
                egui::ComboBox::from_id_salt("proton_ge_release")
                    .selected_text(picked)
                    .show_ui(ui, |ui| {
                        for (i, (tag, asset, _url)) in
                            app.proton_releases.iter().enumerate()
                        {
                            if ui
                                .selectable_value(
                                    &mut app.proton_pick,
                                    i,
                                    format!("{tag} ({asset})"),
                                )
                                .changed()
                            {
                                app.proton_pick = i;
                            }
                        }
                    });
                ui.horizontal(|ui| {
                    // No Steam on this machine: the Steam radio would
                    // create a phantom folder Steam never reads.
                    ui.add_enabled_ui(steam_present(), |ui| {
                        ui.radio_value(&mut app.proton_to_steam, true, "install for Steam too");
                    });
                    ui.radio_value(&mut app.proton_to_steam, false, "install only for the launcher");
                });
                if !steam_present() {
                    app.proton_to_steam = false;
                    ui.label("no Steam install found here, so only the launcher folder is offered");
                } else {
                    ui.label("Steam picks tools up from compatibilitytools.d by itself; the launcher folder is only needed for games launched here.");
                }
                ui.add_enabled_ui(!app.install_inflight, |ui| {
                    if ui.button("Download chosen Proton").clicked() {
                        download(app);
                        app.proton_popup = false;
                    }
                });
                if ui.button("Remove installed Proton…").clicked() {
                    app.proton_remove_popup = true;
                }
            }
            if ui.button("Close").clicked() {
                app.proton_popup = false;
            }
        });
}
