use eframe::egui::{self, collapsing_header::CollapsingState, emath::Rot2, vec2};

use crate::res::icons::{SIDEBAR_CHEVRON_SIZE, SIDEBAR_CHEVRON_STROKE};

pub const SIDEBAR_TITLE_SIZE: f32 = 14.0;
pub const SIDEBAR_GROUP_GAP: f32 = 5.0;

/// Draw across the panel margins while respecting the scroll area's vertical clip.
pub fn sidebar_divider(ui: &mut egui::Ui, frame: egui::Frame) {
    let width = frame.outer_rect(ui.max_rect()).x_range();
    let mut painter = ui.painter().clone();
    painter.set_clip_rect(egui::Rect::from_x_y_ranges(width, ui.clip_rect().y_range()));
    painter.hline(
        width,
        ui.next_widget_position().y,
        egui::Stroke::new(1.0, crate::res::SIDEBAR_DIVIDER),
    );
    ui.add_space(3.0);
}

/// A full-width disclosure row. Returns the header response and the target open state.
pub fn sidebar_section(
    ui: &mut egui::Ui,
    title: &str,
    default_open: bool,
    add_body: impl FnOnce(&mut egui::Ui),
) -> (egui::Response, bool) {
    let id = ui.make_persistent_id(title);
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
    let row_height = ui.text_style_height(&egui::TextStyle::Button).max(ui.spacing().interact_size.y);
    let height = row_height + 6.0;
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), height));
    let mut response = ui
        .interact(rect, id, egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        state.toggle(ui);
        response.mark_changed();
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle, ui.is_enabled(), title));
    ui.ctx().accesskit_node_builder(id, |node| node.set_expanded(state.is_open()));

    if ui.is_rect_visible(rect) {
        // Share the body animation so the chevron also reverses smoothly on a second click.
        let open = state.openness(ui.ctx());
        let color = ui.style().interact(&response).text_color();
        let (_, icon_rect) = ui.spacing().icon_rectangles(rect);
        let center = icon_rect.center();
        let rotation = Rot2::from_angle(open * std::f32::consts::FRAC_PI_2);
        let tip = rotation * vec2(SIDEBAR_CHEVRON_SIZE * 0.25, 0.0);
        let wing = rotation * vec2(0.0, SIDEBAR_CHEVRON_SIZE * 0.5);
        ui.painter().add(egui::Shape::line(
            vec![center - tip - wing, center + tip, center - tip + wing],
            egui::Stroke::new(SIDEBAR_CHEVRON_STROKE, color),
        ));

        let mut font = egui::TextStyle::Button.resolve(ui.style());
        font.size = SIDEBAR_TITLE_SIZE;
        ui.painter().text(
            icon_rect.right_center() + vec2(ui.spacing().icon_spacing, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            font,
            color,
        );
    }

    state.show_body_unindented(ui, |ui| {
        add_body(ui);
        // Separate the next heading without spreading out the controls inside the section.
        ui.add_space(2.0);
    });
    (response, state.is_open())
}
