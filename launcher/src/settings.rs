use crate::{
    account_id_label, auth, i18n, onboarding, open_folder, token_kind, tr, App, DirTarget,
};
#[cfg(not(target_os = "windows"))]
use crate::{detect_protons, short_path};
use eframe::egui;
use std::path::{Path, PathBuf};

impl App {
    pub(crate) fn settings_page(&mut self, ui: &mut egui::Ui) {
        let sect_w = ui.available_width();
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(sect_w);
            ui.set_max_width(sect_w);
            ui.label(tr(&self.config, "settings_appearance"));
            ui.horizontal(|ui| {
                // One dropdown per selector instead of a row of
                // buttons: the current value is the button label.
                ui.label(tr(&self.config, "theme"));
                let cur_theme = tr(&self.config, &format!("theme_{}", self.config.theme));
                ui.menu_button(cur_theme, |ui| {
                    for th in ["dark", "light", "solarized"] {
                        if ui
                            .button(tr(&self.config, &format!("theme_{th}")))
                            .clicked()
                        {
                            self.config.theme = th.to_string();
                            self.save_config();
                            ui.close();
                        }
                    }
                });
                ui.label(tr(&self.config, "language"));
                let cur_lang = tr(&self.config, &format!("lang_{}", self.config.lang));
                ui.menu_button(cur_lang, |ui| {
                    for code in ["en", "pl"] {
                        if ui
                            .button(tr(&self.config, &format!("lang_{code}")))
                            .clicked()
                        {
                            self.config.lang = code.to_string();
                            self.save_config();
                            ui.close();
                        }
                    }
                });
                if ui.button(tr(&self.config, "onboard_setup_guide")).clicked() {
                    self.onboarding = onboarding::Onboarding::new(true);
                    self.settings_page = false;
                }
            });
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(sect_w);
            ui.set_max_width(sect_w);
            ui.label(tr(&self.config, "settings_folders"));
            ui.label(tr(&self.config, "prefix_dir"));
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut self.config.prefix_dir)
                            .desired_width(ui.available_width() - 90.0),
                    )
                    .changed()
                {
                    self.save_config();
                }
                if ui.button(tr(&self.config, "pick_folder")).clicked() {
                    let start = if self.config.prefix_dir.is_empty() {
                        std::path::PathBuf::from("/")
                    } else {
                        PathBuf::from(self.config.prefix_dir.trim())
                    };
                    self.pick_dir(start, DirTarget::PrefixDir);
                }
            });
            #[cfg(not(target_os = "windows"))]
            {
                ui.label(tr(&self.config, "wine_binary_hint"));
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut self.config.wine_binary)
                            .desired_width(ui.available_width()),
                    )
                    .changed()
                {
                    self.save_config();
                }
            }
            ui.label(tr(&self.config, "download_dir_hint"));
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut self.config.download_dir)
                            .desired_width(ui.available_width() - 90.0),
                    )
                    .changed()
                {
                    self.save_config();
                }
                if ui.button(tr(&self.config, "pick_folder")).clicked() {
                    let start = if self.config.download_dir.is_empty() {
                        std::path::PathBuf::from("/")
                    } else {
                        PathBuf::from(self.config.download_dir.trim())
                    };
                    self.pick_dir(start, DirTarget::DownloadDir);
                }
            });
            if ui.button(tr(&self.config, "import_game")).clicked() {
                let start = if !self.config.download_dir.is_empty() {
                    PathBuf::from(self.config.download_dir.trim())
                } else {
                    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/".into()))
                };
                self.pick_dir(start, DirTarget::Import);
            }
            if ui.button(tr(&self.config, "open_download_dir")).clicked() {
                let dir = PathBuf::from(&self.config.download_dir);
                self.status = match open_folder(&dir) {
                    Ok(()) => format!("opened {}", dir.display()),
                    Err(e) => e,
                };
            }
            if ui.button(tr(&self.config, "open_log_file")).clicked() {
                if let Some(p) = auth::log_path() {
                    self.status = match open_folder(Path::new(&p)) {
                        Ok(()) => format!("opened log folder: {p}"),
                        Err(e) => e,
                    };
                }
            }
        });
        #[cfg(not(target_os = "windows"))]
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(sect_w);
            ui.set_max_width(sect_w);
            ui.label(tr(&self.config, "settings_proton"));
            ui.label(tr(&self.config, "proton_dirs_hint"));
            let joined = self.config.proton_dirs.join("\n");
            let mut text = joined.clone();
            if ui
                .add(egui::TextEdit::multiline(&mut text).desired_width(ui.available_width()))
                .changed()
            {
                self.config.proton_dirs = text
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
                self.save_config();
            }
            let found = detect_protons(&self.config.proton_dirs);
            if found.is_empty() {
                ui.label(tr(&self.config, "no_proton_found"));
            }
            // Dropdown instead of a radio wall; paths shown short.
            let picked = if self.config.proton_selected.is_empty() {
                "own wine".to_string()
            } else {
                short_path(&self.config.proton_selected)
            };
            egui::ComboBox::from_id_salt("proton_runtime")
                .selected_text(picked)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(
                            &mut self.config.proton_selected,
                            String::new(),
                            "own wine",
                        )
                        .changed()
                    {
                        self.save_config();
                    }
                    for p in found.clone() {
                        if ui
                            .selectable_value(
                                &mut self.config.proton_selected,
                                p.clone(),
                                short_path(&p),
                            )
                            .changed()
                        {
                            self.save_config();
                        }
                    }
                });
            ui.label(format!(
                "launcher runtime: {}",
                if self.config.proton_selected.is_empty() {
                    "wine"
                } else {
                    "proton"
                }
            ));
            if ui.button(tr(&self.config, "proton_pick_folder")).clicked() {
                let start = if !self.config.proton_dirs.is_empty() {
                    PathBuf::from(&self.config.proton_dirs[0])
                } else {
                    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/".into()))
                };
                self.pick_dir(start, DirTarget::ProtonDirs);
            }
        });
        #[cfg(not(target_os = "windows"))]
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(sect_w);
            ui.set_max_width(sect_w);
            ui.label(tr(&self.config, "proton_ge_hint"));
            ui.label(tr(&self.config, "proton_ge_reco"));
            if ui
                .button(tr(&self.config, "choose_proton_version"))
                .clicked()
            {
                self.proton_popup = true;
                if self.proton_releases.is_empty() {
                    self.load_releases("GloriousEggroll/proton-ge-custom");
                }
            }
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(sect_w);
            ui.set_max_width(sect_w);
            ui.label(tr(&self.config, "settings_data"));
            ui.label(i18n::fill(
                &tr(&self.config, "data_root"),
                &[(
                    "root",
                    &self
                        .store_path
                        .parent()
                        .unwrap_or(Path::new("."))
                        .display()
                        .to_string(),
                )],
            ));
            if ui.button(tr(&self.config, "save_config")).clicked() {
                match serde_json::to_string_pretty(&self.config) {
                    Ok(s) => {
                        // "config saved" must mean the bytes landed;
                        // .ok() hid write failures behind a green lie.
                        match std::fs::write(&self.config_path, s) {
                            Ok(()) => self.status = "config saved".into(),
                            Err(e) => self.status = format!("could not save config: {e}"),
                        }
                    }
                    Err(e) => self.status = format!("config error: {e}"),
                }
            }
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(sect_w);
            ui.set_max_width(sect_w);
            ui.label(tr(&self.config, "login_header"));
            ui.label(tr(&self.config, "login_step_1"));
            ui.horizontal(|ui| {
                #[cfg(target_os = "linux")]
                {
                    let owner = auth::handler_owner();
                    let label = if owner == "other" {
                        tr(&self.config, "handler_repoint")
                    } else {
                        tr(&self.config, "handler_set")
                    };
                    if owner != "launcher" && ui.button(label).clicked() {
                        match auth::install_oculus_handler(&self.config.lang) {
                            Ok(p) => self.status = i18n::fill(
                                tr(&self.config, "login_link_handler").as_str(),
                                &[("status", &p)],
                            ),
                            Err(e) => self.status = i18n::fill(
                                tr(&self.config, "handler_install_failed").as_str(),
                                &[("msg", &e)],
                            ),
                        }
                    }
                }
                #[cfg(target_os = "windows")]
                {
                    let owner = auth::handler_owner();
                    let label = if owner == "launcher" {
                        tr(&self.config, "handler_give_back")
                    } else {
                        tr(&self.config, "handler_take")
                    };
                    if ui.button(label).clicked() {
                        let res = if auth::handler_owner() == "launcher" {
                            auth::uninstall_oculus_handler(&self.config.lang)
                        } else {
                            auth::install_oculus_handler(&self.config.lang)
                        };
                        match res {
                            Ok(p) => self.status = i18n::fill(
                                tr(&self.config, "login_link_handler").as_str(),
                                &[("status", &p)],
                            ),
                            Err(e) => self.status = i18n::fill(
                                tr(&self.config, "handler_change_failed").as_str(),
                                &[("msg", &e)],
                            ),
                        }
                    }
                }
            });
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            ui.label(i18n::fill(
                &tr(&self.config, "login_link_handler"),
                &[("status", &auth::handler_status(&self.config.lang))],
            ));
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            if auth::handler_owner() != "official" {
                ui.label(
                    egui::RichText::new(tr(&self.config, "handler_warning"))
                        .small()
                        .weak(),
                );
            }
            ui.label(tr(&self.config, "login_step_2"));
            ui.horizontal(|ui| {
                if ui.button(tr(&self.config, "login_btn")).clicked() {
                    self.login_in_browser();
                }
                if ui.button(tr(&self.config, "check_login")).clicked() {
                    // Ask the store whether this token still works.
                    // The answer lands in the status line and the
                    // bottom marker (green only when confirmed).
                    if self.session.token.is_empty() {
                        self.status = "paste a login token first".into();
                    } else {
                        self.start_probe();
                    }
                }
            });
            ui.label(tr(&self.config, "login_step_3"));
            ui.add(
                egui::TextEdit::singleline(&mut self.callback_url)
                    .hint_text(tr(&self.config, "login_link_hint"))
                    .desired_width(320.0),
            );
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.session.native_sso_manual)
                    .hint_text("paste a login token here only if Apply says it did not match")
                    .desired_width(320.0),
            );
            if resp.changed() {
                // Handler processes read this field from
                // session.json, so an unsaved paste could never
                // rescue a hash mismatch.
                self.save_session();
            }
            ui.horizontal(|ui| {
                if ui.button(tr(&self.config, "apply_btn")).clicked() {
                    self.redeem_callback();
                }
                if ui.button(tr(&self.config, "logout")).clicked() {
                    self.logout_ask = true;
                }
            });
            ui.label(format!(
                "token: {}  browser login params: {}",
                if self.session.token.is_empty() { "none" } else { "present" },
                if self.session.frl_request.is_empty() {
                    "none"
                } else if self.session.callback_attempted {
                    "stored, last attempt failed"
                } else {
                    "stored, not applied"
                }
            ));
            ui.label(i18n::fill(&tr(&self.config, "token_kind"), &[("kind", token_kind(&self.session.token))]));
            // Persist on change like the store-id field: closing the
            // app without saving used to discard the paste. The token
            // is masked by default; reveal shows what got pasted.
            ui.horizontal(|ui| {
                let mut edit =
                    egui::TextEdit::singleline(&mut self.session.token)
                        .desired_width(300.0);
                if !self.token_revealed {
                    edit = edit.password(true);
                }
                if ui.add(edit).changed() {
                    self.save_session();
                }
                if ui
                    .button(if self.token_revealed { "hide" } else { "reveal" })
                    .clicked()
                {
                    self.token_revealed = !self.token_revealed;
                }
            });
            ui.label("3. Refresh on the main screen fills the list from your account. Open a game, then press Install.");
            ui.horizontal(|ui| {
                let name = self
                    .store
                    .apps
                    .get(self.selected)
                    .map(|g| g.name.clone())
                    .unwrap_or_else(|| "nothing selected".into());
                ui.label(format!("Store id of selected ({name}):"));
                if let Some(g) = self.store.apps.get_mut(self.selected) {
                    // Persist the edit right away: closing Settings without
                    // another action used to drop the typed id silently.
                    if ui.text_edit_singleline(&mut g.meta_app_id).changed() {
                        self.save_store();
                    }
                }
            });
            if let Some(id) = self.verified_account {
                ui.horizontal(|ui| {
                    ui.label(account_id_label(id, self.account_id_revealed));
                    if ui
                        .button(if self.account_id_revealed { "hide" } else { "reveal" })
                        .clicked()
                    {
                        self.account_id_revealed = !self.account_id_revealed;
                    }
                });
            }
        });
        #[cfg(target_os = "windows")]
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(sect_w);
            ui.set_max_width(sect_w);
            ui.label(tr(&self.config, "revive_section"));
            ui.horizontal(|ui| {
                if ui.button(tr(&self.config, "revive_download")).clicked() {
                    self.download_revive_setup();
                }
                if ui
                    .button(tr(&self.config, "revive_run_installer"))
                    .clicked()
                {
                    self.run_revive_installer();
                }
                if ui.button(tr(&self.config, "revive_find")).clicked() {
                    self.find_revive_layer();
                }
            });
            ui.label(tr(&self.config, "revive_vendor_hint"));
            ui.horizontal(|ui| {
                if ui
                    .button(tr(&self.config, "revive_vendor_takeover"))
                    .clicked()
                {
                    self.take_meta_runtime();
                }
                if ui
                    .button(tr(&self.config, "revive_vendor_revert"))
                    .clicked()
                {
                    self.restore_meta_runtime();
                }
            });
            ui.label(tr(&self.config, "revive_dll_hint"));
            let mut text = self.config.revive_dll.clone();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut text)
                        .hint_text("LibOVRRT64_1.dll path")
                        .desired_width(320.0),
                )
                .changed()
            {
                self.config.revive_dll = text.trim().to_string();
                self.save_config();
            }
            ui.label(tr(&self.config, "ovr_server_hint"));
            let mut stext = self.config.ovr_server.clone();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut stext)
                        .hint_text("OVRServer_x64.exe path (optional)")
                        .desired_width(320.0),
                )
                .changed()
            {
                self.config.ovr_server = stext.trim().to_string();
                self.save_config();
            }
        });
    }
}
