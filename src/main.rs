#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod catalogo;
mod listados;
mod navegacion;

use eframe::egui::{self, Align, Layout};
use egui_extras::{Column, TableBuilder};
use listados::Listados;
use navegacion::Modulo;
use std::path::PathBuf;

#[derive(Default)]
struct Editor {
    modulo: Modulo,
    biblioteca: Option<Listados>,
    listas: Vec<String>,
    seleccionada: Option<String>,
    activa: Option<String>,
    csv_para_importar: Option<PathBuf>,
    nombre_nuevo: String,
    productos: Vec<catalogo::Producto>,
    busqueda: String,
    descendente: bool,
    error: Option<String>,
}

impl Editor {
    fn iniciar() -> Self {
        let mut editor = Self::default();
        let biblioteca = match Listados::desde_ejecutable() {
            Ok(biblioteca) => biblioteca,
            Err(error) => {
                editor.error = Some(error);
                return editor;
            }
        };
        let nombres = biblioteca.nombres();
        let ultima = biblioteca.ultima_seleccion();
        editor.biblioteca = Some(biblioteca);
        match nombres {
            Ok(nombres) => editor.listas = nombres,
            Err(error) => {
                editor.error = Some(error);
                return editor;
            }
        }
        match ultima {
            Ok(ultima) => {
                editor.seleccionada = ultima
                    .filter(|nombre| editor.listas.contains(nombre))
                    .or_else(|| editor.listas.first().cloned());
            }
            Err(error) => editor.error = Some(error),
        }
        editor
    }

    fn abrir_listado(&mut self, nombre: String) {
        let Some(biblioteca) = &self.biblioteca else {
            return;
        };
        match biblioteca.abrir(&nombre) {
            Ok(productos) => {
                let aviso = biblioteca.recordar(&nombre).err();
                self.seleccionada = Some(nombre.clone());
                self.activa = Some(nombre);
                self.productos = productos;
                self.busqueda.clear();
                self.error = aviso;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn salir_del_listado(&mut self) {
        self.activa = None;
        self.productos.clear();
        self.busqueda.clear();
        self.error = None;
    }

    fn importar_listado(&mut self) {
        let (Some(biblioteca), Some(origen)) = (&self.biblioteca, &self.csv_para_importar) else {
            return;
        };
        match biblioteca.importar(origen, &self.nombre_nuevo) {
            Ok(nombre) => {
                let aviso = biblioteca.recordar(&nombre).err();
                self.listas.push(nombre.clone());
                self.listas
                    .sort_by_cached_key(|nombre| nombre.to_lowercase());
                self.csv_para_importar = None;
                self.nombre_nuevo.clear();
                self.salir_del_listado();
                self.seleccionada = Some(nombre);
                self.error = aviso;
                self.modulo = Modulo::Productos;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn mostrar_archivos(&mut self, ui: &mut egui::Ui) {
        ui.heading("Importar / Exportar");
        ui.label(
            "Importa un CSV de bServ como una lista nueva. El archivo original no se modifica.",
        );
        ui.add_space(12.0);
        if ui.button("Elegir CSV…").clicked()
            && let Some(ruta) = rfd::FileDialog::new()
                .add_filter("Listado CSV de bServ", &["csv"])
                .pick_file()
        {
            self.error = None;
            self.csv_para_importar = Some(ruta);
        }
        if let Some(ruta) = &self.csv_para_importar {
            ui.label(
                ruta.file_name()
                    .unwrap_or(ruta.as_os_str())
                    .to_string_lossy(),
            );
        }
        ui.add_space(8.0);
        ui.label("Nombre de la lista");
        ui.add(
            egui::TextEdit::singleline(&mut self.nombre_nuevo)
                .desired_width(290.0)
                .hint_text("Ej. Codigos Principal"),
        );
        ui.add_space(8.0);
        let listo = self.biblioteca.is_some()
            && self.csv_para_importar.is_some()
            && !self.nombre_nuevo.trim().is_empty();
        if ui
            .add_enabled(listo, egui::Button::new("Importar listado"))
            .clicked()
        {
            self.importar_listado();
        }
    }

    fn mostrar_listas_guardadas(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Listas de precios");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(egui::Button::new("Importar listado…").corner_radius(10))
                    .clicked()
                {
                    self.error = None;
                    self.modulo = Modulo::Archivos;
                }
            });
        });
        if self.listas.is_empty() {
            ui.label("Importa un CSV para crear tu primera lista de precios.");
            return;
        }
        ui.label("Haz doble clic en una lista para abrirla.");
        ui.add_space(12.0);

        let mut abrir = None;
        egui::ScrollArea::vertical()
            .id_salt("listas_guardadas")
            .show(ui, |ui| {
                let ancho = ui.available_width().min(660.0);
                for nombre in &self.listas {
                    let activa = self.seleccionada.as_ref() == Some(nombre);
                    let respuesta = ui
                        .add_sized(
                            [ancho, 44.0],
                            egui::Button::new(egui::RichText::new(nombre).size(15.0))
                                .selected(activa)
                                .corner_radius(10)
                                .truncate(),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    let con_enter =
                        respuesta.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if respuesta.double_clicked() || con_enter {
                        abrir = Some(nombre.clone());
                    } else if respuesta.clicked() {
                        self.seleccionada = Some(nombre.clone());
                    }
                    ui.add_space(4.0);
                }
            });
        if let Some(nombre) = abrir {
            self.abrir_listado(nombre);
        }
    }

    fn mostrar_productos(&mut self, ui: &mut egui::Ui) {
        let Some(nombre) = self.activa.as_deref() else {
            self.mostrar_listas_guardadas(ui);
            return;
        };
        let salir = ui
            .horizontal(|ui| {
                let espacio_titulo = (ui.available_width() - 156.0).max(0.0);
                ui.add_sized(
                    [espacio_titulo, 32.0],
                    egui::Label::new(egui::RichText::new(nombre).heading()).truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        egui::Button::new("Salir del listado")
                            .min_size(egui::vec2(134.0, 32.0))
                            .corner_radius(10),
                    )
                    .clicked()
                })
                .inner
            })
            .inner;
        if salir {
            self.salir_del_listado();
            ui.ctx().request_repaint();
            return;
        }
        ui.add_space(6.0);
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
        let anterior = self.modulo;
        navegacion::mostrar(ctx, &mut self.modulo);
        if anterior == Modulo::Productos && self.modulo != anterior {
            self.salir_del_listado();
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(navegacion::FONDO)
                    .inner_margin(egui::Margin::same(24)),
            )
            .show(ctx, |ui| {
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
                    Modulo::Archivos => self.mostrar_archivos(ui),
                }
            });
    }
}

fn main() -> eframe::Result {
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 650.0])
            .with_min_inner_size([890.0, 360.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Editor de balanzas",
        opciones,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(Editor::iniciar()))
        }),
    )
}
