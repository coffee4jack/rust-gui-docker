use std::fs;
use std::path::PathBuf;

#[derive(Default)]
struct HolaMundoApp {
    content: String,
    current_file: Option<PathBuf>,
    message: String,
}

impl HolaMundoApp {
    fn open_file(&mut self) {
        let Some(path) = rfd::FileDialog::new().pick_file() else {
            return;
        };

        match fs::read_to_string(&path) {
            Ok(content) => {
                self.content = content;
                self.current_file = Some(path.clone());
                self.message = format!("Abierto: {}", path.display());
            }
            Err(error) => self.message = format!("No se pudo abrir el archivo: {error}"),
        }
    }

    fn save_file(&mut self) {
        if let Some(path) = self.current_file.clone() {
            self.write_file(path);
        } else {
            self.save_as();
        }
    }

    fn save_as(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("sin-titulo.txt")
            .save_file()
        else {
            return;
        };

        self.write_file(path);
    }

    fn write_file(&mut self, path: PathBuf) {
        match fs::write(&path, &self.content) {
            Ok(()) => {
                self.current_file = Some(path.clone());
                self.message = format!("Guardado: {}", path.display());
            }
            Err(error) => self.message = format!("No se pudo guardar el archivo: {error}"),
        }
    }
}

impl eframe::App for HolaMundoApp {
    fn update(&mut self, context: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        eframe::egui::CentralPanel::default().show(context, |ui| {
            ui.heading("¡Hola, Mundo!");
            ui.label("Editor de texto sencillo: abre y guarda archivos en tu equipo.");
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                if ui.button("Abrir").clicked() {
                    self.open_file();
                }
                if ui.button("Guardar").clicked() {
                    self.save_file();
                }
                if ui.button("Guardar como...").clicked() {
                    self.save_as();
                }
            });

            ui.add_space(8.0);
            if let Some(path) = &self.current_file {
                ui.label(format!("Archivo: {}", path.display()));
            } else {
                ui.label("Archivo nuevo");
            }

            ui.separator();
            eframe::egui::ScrollArea::both().show(ui, |ui| {
                ui.add(
                    eframe::egui::TextEdit::multiline(&mut self.content)
                        .desired_width(f32::INFINITY)
                        .desired_rows(24),
                );
            });

            if !self.message.is_empty() {
                ui.separator();
                ui.label(&self.message);
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Hola Mundo en Rust",
        options,
        Box::new(|_creation_context| Ok(Box::new(HolaMundoApp::default()))),
    )
}
