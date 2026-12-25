use std::{path::{Path, PathBuf}, time::UNIX_EPOCH};

use eframe::egui;

use crate::{
    filesystem::{self, FileEntry},
    navigation::NavigationHistory,
};

pub struct WindhackApp {
    history: NavigationHistory,
    path_input: String,
    entries: Vec<FileEntry>,
    show_hidden: bool,
    selected: Option<PathBuf>,
    error: Option<String>,
    shell: crate::shell::ShellState,
}

impl WindhackApp {
    pub fn new(_creation_context: &eframe::CreationContext<'_>) -> Self {
        let initial_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let mut app = Self {
            history: NavigationHistory::new(initial_path.clone()),
            path_input: initial_path.to_string_lossy().into_owned(),
            entries: Vec::new(),
            show_hidden: false,
            selected: None,
            error: None,
            shell: crate::shell::ShellState::default(),
        };
        app.refresh();
        app
    }

    fn navigate_to(&mut self, path: PathBuf) {
        if !path.is_dir() {
            self.error = Some(format!("No se puede abrir la carpeta: {}", path.display()));
            return;
        }
        self.history.push(path);
        self.sync_path();
        self.refresh();
    }

    fn sync_path(&mut self) {
        self.path_input = self.history.current().to_string_lossy().into_owned();
        self.selected = None;
    }

    fn go_back(&mut self) {
        if self.history.back().is_some() {
            self.sync_path();
            self.refresh();
        }
    }

    fn go_forward(&mut self) {
        if self.history.forward().is_some() {
            self.sync_path();
            self.refresh();
        }
    }

    fn go_up(&mut self) {
        if let Some(parent) = self.history.current().parent() {
            self.navigate_to(parent.to_path_buf());
        }
    }

    fn go_to_path_input(&mut self) {
        self.navigate_to(PathBuf::from(self.path_input.trim()));
    }

    fn refresh(&mut self) {
        match filesystem::list_directory(self.history.current()) {
            Ok(entries) => {
                self.entries = entries;
                self.error = None;
            }
            Err(error) => {
                self.entries.clear();
                self.error = Some(format!("No se pudo leer la carpeta: {error}"));
            }
        }
    }

    fn open_entry(&mut self, entry: &FileEntry) {
        if entry.is_directory {
            self.navigate_to(entry.path.clone());
        } else if let Err(error) = open::that(&entry.path) {
            self.error = Some(format!("No se pudo abrir el archivo: {error}"));
        }
    }

    fn activate_path(&mut self, path: &Path) {
        if let Some(entry) = self.entries.iter().find(|entry| entry.path == path).cloned() {
            self.open_entry(&entry);
        }
    }
}

impl eframe::App for WindhackApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        use crate::shell::ActiveSurface;

        egui::TopBottomPanel::top("dynamic_island")
            .exact_height(48.0)
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() * 0.5 - 92.0).max(0.0));
                    ui.label("●  WINHACK");
                    ui.separator();
                    ui.label(self.shell.island.status_text.as_deref().unwrap_or("Vista previa de shell"));
                    if self.shell.island.notification_count > 0 {
                        ui.label(format!("{} avisos", self.shell.island.notification_count));
                    }
                });
            });

        egui::TopBottomPanel::bottom("oxid_dock")
            .exact_height(66.0)
            .show(context, |ui| {
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    let pad = (ui.available_width() * 0.5 - 178.0).max(0.0);
                    ui.add_space(pad);
                    if ui.selectable_label(self.shell.active == ActiveSurface::Desktop, "⌂  Escritorio").clicked() {
                        self.shell.active = ActiveSurface::Desktop;
                    }
                    if ui.selectable_label(self.shell.active == ActiveSurface::Explorer, "▣  Archivos").clicked() {
                        self.shell.active = ActiveSurface::Explorer;
                        self.refresh();
                    }
                    if ui.selectable_label(self.shell.active == ActiveSurface::Launcher, "◈  Aplicaciones").clicked() {
                        self.shell.active = ActiveSurface::Launcher;
                        self.shell.launcher.open = true;
                    }
                    if ui.selectable_label(self.shell.active == ActiveSurface::Settings, "⚙  Ajustes").clicked() {
                        self.shell.active = ActiveSurface::Settings;
                    }
                });
            });

        match self.shell.active {
            ActiveSurface::Desktop => {
                egui::CentralPanel::default().show(context, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(72.0);
                        ui.heading("Winhack");
                        ui.label("Tu escritorio, tus aplicaciones y tus archivos en un solo lugar.");
                        ui.add_space(28.0);
                        ui.horizontal(|ui| {
                            ui.add_space((ui.available_width() * 0.5 - 150.0).max(0.0));
                            if ui.button("▣  Abrir explorador").clicked() {
                                self.shell.active = ActiveSurface::Explorer;
                                self.refresh();
                            }
                            if ui.button("◈  Lanzador").clicked() {
                                self.shell.active = ActiveSurface::Launcher;
                            }
                        });
                        ui.add_space(24.0);
                        if self.shell.settings.show_desktop_icons {
                            ui.horizontal(|ui| {
                                ui.add_space((ui.available_width() * 0.5 - 180.0).max(0.0));
                                for (label, folder) in [("Escritorio", "Desktop"), ("Documentos", "Documents"), ("Descargas", "Downloads")] {
                                    if ui.button(format!("📁  {label}")).clicked() {
                                        if let Some(profile) = std::env::var_os("USERPROFILE") {
                                            self.navigate_to(PathBuf::from(profile).join(folder));
                                            self.shell.active = ActiveSurface::Explorer;
                                        }
                                    }
                                }
                            });
                        }
                        ui.add_space(32.0);
                        ui.label("Vista previa independiente: Windows Explorer sigue disponible y no fue modificado.");
                    });
                });
            }
            ActiveSurface::Explorer => {
                egui::TopBottomPanel::top("explorer_toolbar").show(context, |ui| {
                    ui.horizontal(|ui| {
                        if ui.add_enabled(self.history.can_go_back(), egui::Button::new("←")).clicked() {
                            self.go_back();
                        }
                        if ui.add_enabled(self.history.can_go_forward(), egui::Button::new("→")).clicked() {
                            self.go_forward();
                        }
                        if ui.button("↑").on_hover_text("Subir una carpeta").clicked() {
                            self.go_up();
                        }
                        if ui.button("↻").on_hover_text("Actualizar").clicked() {
                            self.refresh();
                        }
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut self.path_input)
                                .desired_width(f32::INFINITY)
                                .hint_text("Ruta de la carpeta"),
                        );
                        if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                            self.go_to_path_input();
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.show_hidden, "Mostrar ocultos");
                        ui.label(format!("{} elementos", self.entries.len()));
                    });
                });

                egui::CentralPanel::default().show(context, |ui| {
                    if let Some(error) = &self.error {
                        ui.colored_label(egui::Color32::LIGHT_RED, error);
                        ui.add_space(6.0);
                    }
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        egui::Grid::new("file_list").striped(true).show(ui, |ui| {
                            ui.strong("Nombre");
                            ui.strong("Tipo");
                            ui.strong("Tamaño");
                            ui.strong("Modificado");
                            ui.end_row();
                            let visible_entries = self.entries.iter()
                                .filter(|entry| self.show_hidden || !entry.hidden)
                                .cloned()
                                .collect::<Vec<_>>();
                            for entry in visible_entries {
                                let icon = if entry.is_directory { "📁" } else { "📄" };
                                let response = ui.selectable_label(
                                    self.selected.as_ref() == Some(&entry.path),
                                    format!("{icon}  {}", entry.name),
                                );
                                if response.clicked() {
                                    self.selected = Some(entry.path.clone());
                                }
                                if response.double_clicked() {
                                    self.open_entry(&entry);
                                }
                                ui.label(if entry.is_directory { "Carpeta" } else { "Archivo" });
                                ui.label(entry.size.map(filesystem::format_size).unwrap_or_default());
                                ui.label(entry.modified.map(format_time).unwrap_or_default());
                                ui.end_row();
                            }
                        });
                    });
                    if let Some(selected) = self.selected.clone() {
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(selected.file_name().unwrap_or_default().to_string_lossy());
                            if ui.button("Abrir").clicked() {
                                self.activate_path(&selected);
                            }
                        });
                    }
                });
            }
            ActiveSurface::Launcher => {
                egui::CentralPanel::default().show(context, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(56.0);
                        ui.heading("Lanzador de aplicaciones");
                        ui.label("La búsqueda e indexación de aplicaciones se incorporarán en el siguiente paso.");
                        ui.add_space(16.0);
                        ui.add_sized([360.0, 32.0], egui::TextEdit::singleline(&mut self.shell.launcher.query)
                            .hint_text("Buscar una aplicación…"));
                        ui.add_space(18.0);
                        if ui.button("▣  Explorador de archivos").clicked() {
                            self.shell.active = ActiveSurface::Explorer;
                            self.refresh();
                        }
                        if ui.button("⚙  Configuración de Winhack").clicked() {
                            self.shell.active = ActiveSurface::Settings;
                        }
                    });
                });
            }
            ActiveSurface::Settings => {
                egui::CentralPanel::default().show(context, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(48.0);
                        ui.heading("Configuración de Winhack");
                        ui.add_space(16.0);
                        ui.checkbox(&mut self.shell.settings.show_desktop_icons, "Mostrar accesos del escritorio");
                        ui.checkbox(&mut self.shell.settings.start_with_windows, "Iniciar Winhack con Windows (próximamente)");
                        ui.checkbox(&mut self.shell.settings.liquid_glass, "Liquid Glass (desactivado en esta versión)");
                        ui.add_space(12.0);
                        ui.label("Reemplazo de shell: desactivado durante la vista previa.");
                        ui.label("La activación requerirá instalador reversible y una prueba de recuperación.");
                    });
                });
            }
        }

        if self.shell.active == ActiveSurface::Explorer {
            egui::TopBottomPanel::bottom("explorer_status").show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Winhack");
                    ui.separator();
                    ui.label(self.history.current().display().to_string());
                });
            });
        }
    }
}

fn format_time(time: std::time::SystemTime) -> String {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => format!("{} s", duration.as_secs()),
        Err(_) => "—".to_owned(),
    }
}
