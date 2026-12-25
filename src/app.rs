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
        egui::TopBottomPanel::top("toolbar").show(context, |ui| {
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

        egui::TopBottomPanel::bottom("status").show(context, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Winhack · {:?}", self.shell.active));
                ui.separator();
                ui.label(self.history.current().display().to_string());
            });
        });
    }
}

fn format_time(time: std::time::SystemTime) -> String {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => format!("{} s", duration.as_secs()),
        Err(_) => "—".to_owned(),
    }
}
