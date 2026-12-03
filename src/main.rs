#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod catalogo;

use eframe::egui::{self, Align, Layout};
use egui_extras::{Column, TableBuilder};
use std::path::PathBuf;

#[derive(Default, PartialEq, Eq)]
enum Modulo {
    Balanzas,
    #[default]
    Productos,
    Archivos,
}

#[derive(Default)]
struct Editor {
    modulo: Modulo,
    ruta: Option<PathBuf>,
    productos: Vec<catalogo::Producto>,
    busqueda: String,
    descendente: bool,
    error: Option<String>,
}

impl Editor {
    fn elegir_csv(&mut self) {
        let Some(ruta) = rfd::FileDialog::new()
            .add_filter("Listado CSV de bServ", &["csv"])
            .pick_file()
        else {
            return;
        };
        match catalogo::abrir(&ruta) {
            Ok(productos) => {
                self.ruta = Some(ruta);
                self.productos = productos;
                self.error = None;
                self.busqueda.clear();
                self.modulo = Modulo::Productos;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn mostrar_productos(&mut self, ui: &mut egui::Ui) {
        let Some(ruta) = self.ruta.as_ref() else {
            ui.label("Abre un CSV de bServ para consultar los productos.");
            if ui.button("Abrir CSV…").clicked() {
                self.elegir_csv();
            }
            return;
        };
        let nombre = ruta
            .file_name()
            .unwrap_or(ruta.as_os_str())
            .to_string_lossy();
        let abrir_otro = ui
            .horizontal_wrapped(|ui| {
                ui.label(nombre.as_ref());
                ui.button("Abrir otro CSV…").clicked()
            })
            .inner;
        if abrir_otro {
            self.elegir_csv();
        }
        ui.horizontal(|ui| {
            ui.label("Buscar:");
            ui.add(
                egui::TextEdit::singleline(&mut self.busqueda)
                    .hint_text("PLU, N.º Item o descripción"),
            );
        });
        let filtro = self.busqueda.trim().to_lowercase();
        let mut visibles: Vec<_> = self
            .productos
            .iter()
            .filter(|p| {
                filtro.is_empty()
                    || p.campos[0].contains(&filtro)
                    || p.campos[1].contains(&filtro)
                    || p.campos[2].to_lowercase().contains(&filtro)
            })
            .collect();
        if self.descendente {
            visibles.reverse();
        }
        ui.label(format!(
            "Mostrando {} de {} registros · Solo lectura",
            visibles.len(),
            self.productos.len()
        ));
        let mut invertir = false;
        TableBuilder::new(ui)
            .striped(true)
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::initial(90.0))
            .column(Column::initial(155.0))
            .column(Column::remainder().at_least(145.0))
            .column(Column::initial(100.0))
            .column(Column::initial(110.0))
            .resizable(true)
            .header(26.0, |mut cabecera| {
                cabecera.col(|ui| {
                    let titulo = if self.descendente {
                        "PLU ↓"
                    } else {
                        "PLU ↑"
                    };
                    invertir = ui.button(titulo).clicked();
                });
                for titulo in ["N.º Item", "Descripción", "Precio", "Tipo de precio"] {
                    cabecera.col(|ui| {
                        ui.strong(titulo);
                    });
                }
            })
            .body(|cuerpo| {
                cuerpo.rows(23.0, visibles.len(), |mut fila| {
                    let p = visibles[fila.index()];
                    for indice in [0, 1, 2, 3, 11] {
                        fila.col(|ui| {
                            let texto = match (indice, &p.campos[indice]) {
                                (11, "0") => "Por peso",
                                (11, "1") => "Por pieza",
                                (_, valor) => valor,
                            };
                            ui.label(texto);
                        });
                    }
                });
            });
        if invertir {
            self.descendente = !self.descendente;
            ui.ctx().request_repaint();
        }
    }
}

impl eframe::App for Editor {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("modulos").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.modulo, Modulo::Balanzas, "Balanzas");
                ui.selectable_value(&mut self.modulo, Modulo::Productos, "Productos");
                ui.selectable_value(&mut self.modulo, Modulo::Archivos, "Importar / Exportar");
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            match self.modulo {
                Modulo::Balanzas => {
                    ui.heading("Balanzas");
                    ui.label(
                        "Configuración y transmisión pendientes. Este prototipo no usa la red.",
                    );
                }
                Modulo::Productos => self.mostrar_productos(ui),
                Modulo::Archivos => {
                    ui.heading("Importar / Exportar");
                    ui.label(
                        "Por ahora puedes abrir un CSV para consultarlo sin modificar el archivo.",
                    );
                    if ui.button("Abrir CSV…").clicked() {
                        self.elegir_csv();
                    }
                }
            }
        });
    }
}

fn main() -> eframe::Result {
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 620.0])
            .with_min_inner_size([620.0, 360.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Editor de balanzas",
        opciones,
        Box::new(|_| Ok(Box::new(Editor::default()))),
    )
}
