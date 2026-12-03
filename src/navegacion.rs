use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Frame, Margin, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, WidgetInfo, WidgetType, vec2,
};

pub(crate) const FONDO: Color32 = Color32::from_rgb(14, 14, 16);
const PANEL: Color32 = Color32::from_rgb(21, 21, 24);
const BORDE: Color32 = Color32::from_rgb(41, 41, 46);
const SELECCION: Color32 = Color32::from_rgb(41, 41, 47);
const TEXTO: Color32 = Color32::from_rgb(241, 241, 244);
const SECUNDARIO: Color32 = Color32::from_rgb(173, 173, 183);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Modulo {
    #[default]
    Productos,
    Balanzas,
    Archivos,
}

impl Modulo {
    const ORDEN: [Self; 3] = [Self::Productos, Self::Balanzas, Self::Archivos];

    fn titulo(self) -> &'static str {
        match self {
            Self::Productos => "Productos",
            Self::Balanzas => "Balanzas",
            Self::Archivos => "Importar / Exportar",
        }
    }

    fn dibujar_icono(self, painter: &Painter, centro: Pos2, color: Color32) {
        let borde = Stroke::new(1.45_f32, color);
        let punto = |x, y| centro + vec2(x, y);
        let linea = |x1, y1, x2, y2| painter.line_segment([punto(x1, y1), punto(x2, y2)], borde);
        match self {
            Self::Productos => {
                let caja = Rect::from_center_size(centro, vec2(15.0, 13.0));
                painter.rect_stroke(caja, 2, borde, StrokeKind::Inside);
                linea(-7.0, -2.0, 7.0, -2.0);
                linea(-2.0, 2.0, 2.0, 2.0);
            }
            Self::Balanzas => {
                let caja = Rect::from_center_size(centro, vec2(15.0, 14.0));
                painter.rect_stroke(caja, 3, borde, StrokeKind::Inside);
                painter.circle_stroke(punto(0.0, -1.0), 3.3, borde);
                linea(0.0, -1.0, 1.6, -2.6);
            }
            Self::Archivos => {
                linea(-7.0, -3.5, 7.0, -3.5);
                linea(3.5, -7.0, 7.0, -3.5);
                linea(3.5, 0.0, 7.0, -3.5);
                linea(-7.0, 3.5, 7.0, 3.5);
                linea(-7.0, 3.5, -3.5, 0.0);
                linea(-7.0, 3.5, -3.5, 7.0);
            }
        }
    }
}

pub(crate) fn mostrar(ctx: &egui::Context, activo: &mut Modulo) {
    egui::SidePanel::left("navegacion")
        .exact_width(232.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(FONDO).inner_margin(Margin {
            left: 16,
            right: 0,
            top: 16,
            bottom: 16,
        }))
        .show(ctx, |ui| {
            Frame::new()
                .fill(PANEL)
                .stroke(Stroke::new(1.0_f32, BORDE))
                .corner_radius(18)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    encabezado(ui);
                    ui.add_space(22.0);
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("MÓDULOS")
                                .size(11.0)
                                .strong()
                                .color(SECUNDARIO),
                        );
                    });
                    ui.add_space(7.0);
                    for modulo in Modulo::ORDEN {
                        if opcion(ui, modulo, *activo == modulo) {
                            *activo = modulo;
                        }
                    }
                });
        });
}

fn encabezado(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let (insignia, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(insignia, 10, SELECCION);
        painter.rect_stroke(
            insignia,
            10,
            Stroke::new(1.0_f32, BORDE),
            StrokeKind::Inside,
        );
        let centro = insignia.center();
        let borde = Stroke::new(1.45_f32, TEXTO);
        painter.rect_stroke(
            Rect::from_center_size(centro, vec2(16.0, 14.0)),
            2,
            borde,
            StrokeKind::Inside,
        );
        painter.line_segment([centro + vec2(-7.0, -3.0), centro + vec2(7.0, -3.0)], borde);
        painter.line_segment([centro + vec2(-2.5, -3.0), centro + vec2(-2.5, 6.0)], borde);
        ui.add_space(3.0);
        ui.label(
            egui::RichText::new("Editor de balanzas")
                .size(15.0)
                .strong()
                .color(TEXTO),
        );
    });
}

fn opcion(ui: &mut egui::Ui, modulo: Modulo, activo: bool) -> bool {
    let (rect, respuesta) =
        ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let titulo = modulo.titulo();
    respuesta
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, activo, titulo));
    let respuesta = respuesta.on_hover_cursor(CursorIcon::PointingHand);
    let painter = ui.painter();
    if activo || respuesta.hovered() || respuesta.has_focus() {
        let fondo = if activo {
            SELECCION
        } else {
            Color32::from_rgb(32, 32, 36)
        };
        painter.rect_filled(rect, 12, fondo);
    }
    if respuesta.has_focus() {
        painter.rect_stroke(
            rect,
            12,
            Stroke::new(1.0_f32, SECUNDARIO),
            StrokeKind::Inside,
        );
    }

    let color = if activo || respuesta.hovered() {
        TEXTO
    } else {
        SECUNDARIO
    };
    let centro_y = rect.center().y;
    modulo.dibujar_icono(painter, egui::pos2(rect.left() + 21.0, centro_y), color);
    painter.text(
        egui::pos2(rect.left() + 39.0, centro_y),
        Align2::LEFT_CENTER,
        titulo,
        FontId::proportional(14.0),
        color,
    );
    if activo {
        painter.circle_filled(egui::pos2(rect.right() - 13.0, centro_y), 2.5, TEXTO);
    }
    respuesta.clicked()
}
