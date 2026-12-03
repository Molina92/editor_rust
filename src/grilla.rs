use crate::catalogo::{Campo, Producto};
use eframe::egui::{
    self, Align, CursorIcon, Event, EventFilter, Id, ImeEvent, Key, Layout, Modifiers, Ui,
    popup::{PopupCloseBehavior, popup_below_widget},
};
use egui_extras::{Column, TableBuilder};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Celda {
    pub(crate) fila: usize,
    pub(crate) campo: Campo,
}

pub(crate) struct Cambio {
    pub(crate) celda: Celda,
    pub(crate) valor: String,
    pub(crate) destino: Celda,
}

struct Edicion {
    celda: Celda,
    valor: String,
    enfocar: bool,
    reemplazo_directo: bool,
}

#[derive(Default)]
pub(crate) struct Grilla {
    seleccion: Option<Celda>,
    edicion: Option<Edicion>,
    desplazar: bool,
    tipo_por_unidad: bool,
}

#[derive(Clone, Copy)]
enum Movimiento {
    Fila(i8),
    Columna(i8),
    Tab(i8),
}

impl Grilla {
    pub(crate) fn mostrar(
        &mut self,
        ui: &mut Ui,
        productos: &[&Producto],
        descendente: &mut bool,
    ) -> Option<Cambio> {
        let foco = foco_grilla(ui);
        let foco_editor = foco.with("edicion");
        // Keep the grid's focus ID alive without adding it to egui's spatial arrow navigation.
        ui.ctx().check_for_id_clash(
            foco,
            egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::splat(1.0)),
            "foco de la grilla",
        );
        ui.memory_mut(|mem| {
            mem.set_focus_lock_filter(
                foco,
                EventFilter {
                    tab: true,
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
        if let Some(celda) = self.seleccion
            && !productos.iter().any(|p| p.fila == celda.fila)
        {
            *self = Self::default();
            ui.memory_mut(|mem| {
                mem.surrender_focus(foco);
                mem.surrender_focus(foco_editor);
                mem.close_popup();
            });
        }

        let mut confirmar = None;
        if let Some(edicion) = &self.edicion {
            if ui.memory(|mem| mem.has_focus(foco_editor) || mem.had_focus_last_frame(foco_editor))
                || edicion.enfocar
            {
                if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                    self.edicion = None;
                    ui.memory_mut(|mem| mem.request_focus(foco));
                } else if let Some(mov) = ui.input_mut(|i| {
                    tecla_confirmar(i).or_else(|| tecla_flecha(i, edicion.reemplazo_directo))
                }) {
                    confirmar = Some(mover(edicion.celda, productos, mov));
                }
            }
        } else if let Some(celda) = self.seleccion
            && ui.memory(|mem| mem.has_focus(foco) && !mem.any_popup_open())
        {
            if celda.campo == Campo::Tipo
                && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space))
                && let Some(p) = productos.iter().find(|p| p.fila == celda.fila)
            {
                self.tipo_por_unidad = Campo::Tipo.valor(p) == "1";
                ui.memory_mut(|mem| mem.open_popup(popup_tipo(foco, celda.fila)));
            } else if celda.campo != Campo::Tipo
                && let Some(texto) = ui.input_mut(tomar_texto)
            {
                self.iniciar(celda, texto, true);
                if let Some(mov) = ui.input_mut(tecla_mover) {
                    confirmar = Some(mover(celda, productos, mov));
                }
            } else if let Some(mov) = ui.input_mut(tecla_mover) {
                self.seleccion = Some(mover(celda, productos, mov));
                self.desplazar = true;
            }
        }

        let mut invertir = false;
        let mut clic = None;
        let mut cambio_tipo = None;
        let mut tabla = TableBuilder::new(ui)
            .id_salt("grilla_productos")
            .striped(true)
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::initial(90.0))
            .column(Column::initial(155.0))
            .column(Column::remainder().at_least(145.0))
            .column(Column::initial(100.0))
            .column(Column::initial(115.0))
            .resizable(true);
        if std::mem::take(&mut self.desplazar)
            && let Some(celda) = self.seleccion
            && let Some(indice) = productos.iter().position(|p| p.fila == celda.fila)
        {
            tabla = tabla.scroll_to_row(indice, None);
        }
        tabla
            .header(28.0, |mut cabecera| {
                cabecera.col(|ui| {
                    let titulo = if *descendente {
                        "PLU (desc.)"
                    } else {
                        "PLU (asc.)"
                    };
                    invertir = ui.button(titulo).clicked();
                });
                for titulo in ["N.º Item", "Descripción", "Precio", "Tipo de venta"] {
                    cabecera.col(|ui| {
                        ui.strong(titulo);
                    });
                }
            })
            .body(|cuerpo| {
                cuerpo.rows(27.0, productos.len(), |mut fila| {
                    let producto = productos[fila.index()];
                    for campo in Campo::VISIBLES {
                        let celda = Celda {
                            fila: producto.fila,
                            campo,
                        };
                        fila.col(|ui| {
                            let ancho = ui.available_width();
                            if let Some(edicion) = self.edicion.as_mut()
                                && edicion.celda == celda
                            {
                                if std::mem::take(&mut edicion.enfocar) {
                                    ui.memory_mut(|mem| mem.request_focus(foco_editor));
                                }
                                ui.add_sized(
                                    [ancho, 25.0],
                                    egui::TextEdit::singleline(&mut edicion.valor)
                                        .id(foco_editor)
                                        .lock_focus(true)
                                        .return_key(None),
                                );
                                ui.memory_mut(|mem| {
                                    mem.set_focus_lock_filter(
                                        foco_editor,
                                        EventFilter {
                                            tab: true,
                                            horizontal_arrows: true,
                                            vertical_arrows: true,
                                            escape: true,
                                        },
                                    );
                                });
                                return;
                            }
                            let valor = campo.valor(producto);
                            let respuesta = ui.add_sized(
                                [ancho, 25.0],
                                egui::Button::new(texto_celda(campo, valor))
                                    .frame(false)
                                    .selected(self.seleccion == Some(celda))
                                    .corner_radius(5)
                                    .truncate(),
                            );
                            if respuesta.clicked() {
                                clic = Some((celda, valor, respuesta.double_clicked()));
                            }
                            if campo == Campo::Tipo {
                                let popup = popup_tipo(foco, producto.fila);
                                let respuesta = respuesta
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text(
                                        "Doble clic o Espacio para elegir el tipo de venta",
                                    );
                                if respuesta.double_clicked() && self.edicion.is_none() {
                                    self.tipo_por_unidad = valor == "1";
                                    ui.memory_mut(|mem| mem.open_popup(popup));
                                }
                                if let Some(Some(tipo)) = popup_below_widget(
                                    ui,
                                    popup,
                                    &respuesta,
                                    PopupCloseBehavior::CloseOnClickOutside,
                                    |ui| elegir_tipo(ui, &mut self.tipo_por_unidad),
                                ) {
                                    ui.memory_mut(|mem| mem.close_popup());
                                    cambio_tipo = Some(Cambio {
                                        celda,
                                        valor: tipo.into(),
                                        destino: celda,
                                    });
                                }
                            }
                        });
                    }
                });
            });
        if invertir {
            *descendente = !*descendente;
            ui.ctx().request_repaint();
        }
        if let Some((celda, valor, doble)) = clic {
            if self.edicion.is_some() {
                confirmar = Some(celda);
            } else {
                self.seleccion = Some(celda);
                if doble && celda.campo != Campo::Tipo {
                    self.iniciar(celda, valor.to_owned(), false);
                } else {
                    ui.memory_mut(|mem| mem.request_focus(foco));
                }
                ui.ctx().request_repaint();
            }
        }
        cambio_tipo.or_else(|| {
            let destino = confirmar?;
            let edicion = self.edicion.as_ref()?;
            Some(Cambio {
                celda: edicion.celda,
                valor: edicion.valor.clone(),
                destino,
            })
        })
    }

    fn iniciar(&mut self, celda: Celda, valor: String, reemplazo_directo: bool) {
        self.edicion = Some(Edicion {
            celda,
            valor,
            enfocar: true,
            reemplazo_directo,
        });
    }

    pub(crate) fn guardado(&mut self, ui: &Ui, destino: Celda) {
        self.edicion = None;
        self.seleccion = Some(destino);
        self.desplazar = true;
        ui.memory_mut(|mem| mem.request_focus(foco_grilla(ui)));
        ui.ctx().request_repaint();
    }

    pub(crate) fn conservar_borrador(&mut self, ui: &Ui) {
        if let Some(edicion) = &mut self.edicion {
            edicion.enfocar = true;
        }
        ui.ctx().request_repaint();
    }
}

fn foco_grilla(ui: &Ui) -> Id {
    ui.make_persistent_id("foco_grilla_productos")
}

fn popup_tipo(foco: Id, fila: usize) -> Id {
    foco.with(("tipo", fila))
}

fn texto_celda(campo: Campo, valor: &str) -> &str {
    match (campo, valor) {
        (Campo::Tipo, "0") => "Por peso",
        (Campo::Tipo, "1") => "Por unidad",
        (_, valor) => valor,
    }
}

fn elegir_tipo(ui: &mut Ui, por_unidad: &mut bool) -> Option<&'static str> {
    let confirmar = ui.input_mut(|i| {
        if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
            *por_unidad = false;
        } else if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
            *por_unidad = true;
        }
        i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Space)
    });
    if confirmar {
        return Some(if *por_unidad { "1" } else { "0" });
    }
    [("0", "Por peso"), ("1", "Por unidad")]
        .into_iter()
        .find_map(|(valor, etiqueta)| {
            ui.selectable_label(*por_unidad == (valor == "1"), etiqueta)
                .clicked()
                .then_some(valor)
        })
}

fn tecla_confirmar(i: &mut egui::InputState) -> Option<Movimiento> {
    for (modificadores, tecla, movimiento) in [
        (Modifiers::SHIFT, Key::Tab, Movimiento::Tab(-1)),
        (Modifiers::NONE, Key::Tab, Movimiento::Tab(1)),
        (Modifiers::NONE, Key::Enter, Movimiento::Fila(1)),
    ] {
        if i.consume_key(modificadores, tecla) {
            return Some(movimiento);
        }
    }
    None
}

fn tecla_mover(i: &mut egui::InputState) -> Option<Movimiento> {
    tecla_confirmar(i).or_else(|| tecla_flecha(i, true))
}

fn tecla_flecha(i: &mut egui::InputState, horizontal: bool) -> Option<Movimiento> {
    [
        (Key::ArrowLeft, Movimiento::Columna(-1), horizontal),
        (Key::ArrowRight, Movimiento::Columna(1), horizontal),
        (Key::ArrowUp, Movimiento::Fila(-1), true),
        (Key::ArrowDown, Movimiento::Fila(1), true),
    ]
    .into_iter()
    .find_map(|(tecla, mov, habilitada)| {
        (habilitada && i.consume_key(Modifiers::NONE, tecla)).then_some(mov)
    })
}

fn tomar_texto(i: &mut egui::InputState) -> Option<String> {
    let mut texto = String::new();
    i.events.retain(|evento| match evento {
        Event::Text(valor) | Event::Paste(valor) | Event::Ime(ImeEvent::Commit(valor)) => {
            texto.push_str(valor);
            false
        }
        _ => true,
    });
    (!texto.is_empty()).then_some(texto)
}

fn mover(celda: Celda, productos: &[&Producto], movimiento: Movimiento) -> Celda {
    let Some(fila) = productos.iter().position(|p| p.fila == celda.fila) else {
        return celda;
    };
    let campos = Campo::VISIBLES;
    let Some(col) = campos.iter().position(|campo| *campo == celda.campo) else {
        return celda;
    };
    let desplazar = |indice: usize, delta: i8, len: usize| {
        indice
            .saturating_add_signed(isize::from(delta))
            .min(len - 1)
    };
    let (fila, col) = match movimiento {
        Movimiento::Fila(delta) => (desplazar(fila, delta, productos.len()), col),
        Movimiento::Columna(delta) => (fila, desplazar(col, delta, campos.len())),
        Movimiento::Tab(delta) => {
            let indice = desplazar(
                fila * campos.len() + col,
                delta,
                productos.len() * campos.len(),
            );
            (indice / campos.len(), indice % campos.len())
        }
    };
    Celda {
        fila: productos[fila].fila,
        campo: campos[col],
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use egui::{FullOutput, PointerButton, Pos2, RawInput, Rect, epaint::Shape, vec2};

    struct Pantalla {
        contexto: egui::Context,
        grilla: Grilla,
        productos: Vec<Producto>,
        tiempo: f64,
    }

    impl Pantalla {
        fn nueva() -> Self {
            let csv = "Nº PLU,Item,Descripcion,Precio,Peso,Cantidad,Familia,Caducidad,Venta,Extra,Etiqueta,Tipo,Tara\n\
                       949,0000000000949,PIÑA,1000,0,0,0,0,0,0,0,1,0\n\
                       950,0000000000950,PERA,2000,0,0,0,0,0,0,0,1,0\n";
            Self {
                contexto: egui::Context::default(),
                grilla: Grilla::default(),
                productos: crate::catalogo::leer(csv.as_bytes()).unwrap(),
                tiempo: 0.0,
            }
        }

        fn frame(&mut self, eventos: Vec<Event>) -> (FullOutput, Option<Cambio>) {
            self.tiempo += 0.035;
            let productos: Vec<_> = self.productos.iter().collect();
            let mut cambio = None;
            let salida = self.contexto.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 500.0))),
                    time: Some(self.tiempo),
                    events: eventos,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        cambio = self.grilla.mostrar(ui, &productos, &mut false);
                        if let Some(ref guardado) = cambio {
                            self.grilla.guardado(ui, guardado.destino);
                        }
                    });
                },
            );
            (salida, cambio)
        }

        fn clic(&mut self, pos: Pos2) -> (FullOutput, Option<Cambio>) {
            let evento = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            self.frame(vec![Event::PointerMoved(pos), evento(true)]);
            self.frame(vec![evento(false)])
        }

        fn tecla(&mut self, key: Key) -> Option<Cambio> {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }])
            .1
        }
    }

    fn posicion(salida: &FullOutput, texto: &str) -> Pos2 {
        fn buscar(forma: &Shape, texto: &str) -> Option<Pos2> {
            match forma {
                Shape::Text(t) if t.galley.text() == texto => Some(t.pos + t.galley.size() / 2.0),
                Shape::Vec(formas) => formas.iter().find_map(|forma| buscar(forma, texto)),
                _ => None,
            }
        }
        salida
            .shapes
            .iter()
            .find_map(|s| buscar(&s.shape, texto))
            .unwrap()
    }

    #[test]
    fn escribir_reemplaza_el_precio_y_enter_baja_a_la_siguiente_fila() {
        let mut pantalla = Pantalla::nueva();
        let salida = pantalla.frame(vec![]).0;
        pantalla.clic(posicion(&salida, "1000"));
        pantalla.frame(vec![Event::Text("3".into())]);
        pantalla.frame(vec![Event::Text("900".into())]);
        let cambio = pantalla.tecla(Key::Enter).unwrap();
        assert_eq!(
            cambio.celda,
            Celda {
                fila: 0,
                campo: Campo::Precio
            }
        );
        assert_eq!(cambio.valor, "3900");
        assert_eq!(
            cambio.destino,
            Celda {
                fila: 1,
                campo: Campo::Precio
            }
        );
    }

    #[test]
    fn doble_clic_abre_las_opciones_de_tipo() {
        let mut pantalla = Pantalla::nueva();
        let salida = pantalla.frame(vec![]).0;
        let tipo = posicion(&salida, "Por unidad");
        pantalla.clic(tipo);
        pantalla.clic(tipo);
        let salida = pantalla.frame(vec![]).0;
        let cambio = pantalla.clic(posicion(&salida, "Por peso")).1.unwrap();
        assert_eq!(
            cambio.celda,
            Celda {
                fila: 0,
                campo: Campo::Tipo
            }
        );
        assert_eq!(cambio.valor, "0");
    }

    #[test]
    fn tab_confirma_y_pasa_a_la_siguiente_columna() {
        let mut pantalla = Pantalla::nueva();
        let salida = pantalla.frame(vec![]).0;
        pantalla.clic(posicion(&salida, "PIÑA"));
        pantalla.frame(vec![Event::Text("PIÑÓN".into())]);
        let cambio = pantalla.tecla(Key::Tab).unwrap();
        assert_eq!(cambio.valor, "PIÑÓN");
        assert_eq!(
            cambio.destino,
            Celda {
                fila: 0,
                campo: Campo::Precio
            }
        );
    }

    #[test]
    fn escape_cancela_el_borrador_sin_confirmar_cambios() {
        let mut pantalla = Pantalla::nueva();
        let salida = pantalla.frame(vec![]).0;
        pantalla.clic(posicion(&salida, "1000"));
        pantalla.frame(vec![Event::Text("500".into())]);
        assert!(pantalla.tecla(Key::Escape).is_none());
        assert!(pantalla.grilla.edicion.is_none());
        assert_eq!(Campo::Precio.valor(&pantalla.productos[0]), "1000");
    }

    #[test]
    fn las_cuatro_flechas_navegan_aun_despues_de_esperar() {
        let mut pantalla = Pantalla::nueva();
        let salida = pantalla.frame(vec![]).0;
        pantalla.clic(posicion(&salida, "PIÑA"));
        pantalla.frame(vec![]);
        pantalla.frame(vec![]);
        for (tecla, fila, campo) in [
            (Key::ArrowRight, 0, Campo::Precio),
            (Key::ArrowDown, 1, Campo::Precio),
            (Key::ArrowLeft, 1, Campo::Descripcion),
            (Key::ArrowUp, 0, Campo::Descripcion),
        ] {
            assert!(pantalla.tecla(tecla).is_none());
            assert_eq!(pantalla.grilla.seleccion, Some(Celda { fila, campo }));
        }
    }

    #[test]
    fn escribe_sobre_una_celda_navegada_y_guarda_con_flechas() {
        let mut pantalla = Pantalla::nueva();
        let salida = pantalla.frame(vec![]).0;
        pantalla.clic(posicion(&salida, "PIÑA"));
        pantalla.tecla(Key::ArrowRight);
        pantalla.frame(vec![Event::Text("2500".into())]);
        let precio = pantalla.tecla(Key::ArrowLeft).unwrap();
        assert_eq!(
            precio.celda,
            Celda {
                fila: 0,
                campo: Campo::Precio
            }
        );
        assert_eq!(precio.valor, "2500");
        assert_eq!(
            precio.destino,
            Celda {
                fila: 0,
                campo: Campo::Descripcion
            }
        );

        pantalla.frame(vec![Event::Text("PIÑÓN".into())]);
        let descripcion = pantalla.tecla(Key::ArrowDown).unwrap();
        assert_eq!(descripcion.valor, "PIÑÓN");
        assert_eq!(
            descripcion.destino,
            Celda {
                fila: 1,
                campo: Campo::Descripcion
            }
        );
    }

    #[test]
    fn al_corregir_con_doble_clic_una_flecha_horizontal_no_confirma() {
        let mut pantalla = Pantalla::nueva();
        let salida = pantalla.frame(vec![]).0;
        let descripcion = posicion(&salida, "PIÑA");
        pantalla.clic(descripcion);
        pantalla.clic(descripcion);
        pantalla.frame(vec![]);
        assert!(pantalla.tecla(Key::ArrowLeft).is_none());
        assert!(pantalla.grilla.edicion.is_some());
    }

    #[test]
    fn abre_y_elige_el_tipo_solo_con_el_teclado() {
        let mut pantalla = Pantalla::nueva();
        let salida = pantalla.frame(vec![]).0;
        pantalla.clic(posicion(&salida, "1000"));
        pantalla.tecla(Key::ArrowRight);
        assert!(pantalla.tecla(Key::Space).is_none());
        assert!(pantalla.tecla(Key::ArrowUp).is_none());
        let tipo = pantalla.tecla(Key::Space).unwrap();
        assert_eq!(
            tipo.celda,
            Celda {
                fila: 0,
                campo: Campo::Tipo
            }
        );
        assert_eq!(tipo.valor, "0");
    }
}
