use eframe::egui::{pos2, Color32, Painter, Rect, Response, RichText, Tooltip, Ui};

use crate::res::PLOT_CURSOR_STROKE;

pub(super) fn draw_plot_hover(
    painter: &Painter,
    rect: Rect,
    x: f32,
    response: &Response,
    lines: &[(String, Color32)],
    footer: impl FnOnce(&mut Ui),
) {
    let mut y = rect.top();
    while y < rect.bottom() {
        let end = (y + 6.0).min(rect.bottom());
        painter.line_segment([pos2(x, y), pos2(x, end)], PLOT_CURSOR_STROKE);
        y = end + 4.0;
    }

    // Keep the selected position visible while the menu is open.
    if response.context_menu_opened() {
        return;
    }
    // Follow the pointer immediately, even while it is moving.
    Tooltip::for_widget(response).at_pointer().gap(12.0).show(|ui| {
        ui.set_max_width(300.0);
        for (text, color) in lines {
            ui.label(RichText::new(text).monospace().color(*color));
        }
        footer(ui);
    });
}
