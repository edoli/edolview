use std::ops::RangeInclusive;

use eframe::egui;

use crate::{
    model::ImageData,
    res::{icons::Icons, SLIDER_NEGATIVE_FILL, SLIDER_POSITIVE_FILL},
    switch,
    ui::{
        component::{
            egui_ext::{Size, UiExt},
            CustomSlider,
        },
        edit_history::{value_edit_active, Bound, EditHistory, EditValue},
        field_input::cancellable_number,
        gpu::{ScaleMode, ShaderParams},
    },
    util::expression::parse_number_expression,
};

fn scale_mode_name(scale_mode: ScaleMode) -> &'static str {
    match scale_mode {
        ScaleMode::Linear => "Linear",
        ScaleMode::Absolute => "Absolute",
        ScaleMode::Inverse => "Inverse",
        ScaleMode::Log => "Log",
    }
}

fn scale_mode_icon<'a>(icons: &'a Icons, ctx: &'a egui::Context, scale_mode: ScaleMode) -> egui::Image<'a> {
    match scale_mode {
        ScaleMode::Linear => icons.get_scale_linear(ctx),
        ScaleMode::Absolute => icons.get_scale_absolute(ctx),
        ScaleMode::Inverse => icons.get_scale_inverse(ctx),
        ScaleMode::Log => icons.get_scale_log(ctx),
    }
}

pub(in crate::ui) fn display_controls_ui(
    ui: &mut egui::Ui,
    icons: &Icons,
    image: &ImageData,
    channel: Option<usize>,
    shader: &mut ShaderParams,
    history: &mut EditHistory,
) {
    let (scale_mode, auto_minmax, min_v, max_v) = match channel {
        Some(i) => (
            &mut shader.scale_mode_channels[i],
            &mut shader.auto_minmax_channels[i],
            &mut shader.min_v_channels[i],
            &mut shader.max_v_channels[i],
        ),
        None => (
            &mut shader.scale_mode,
            &mut shader.auto_minmax,
            &mut shader.min_v,
            &mut shader.max_v,
        ),
    };
    let ctx = ui.ctx().clone();
    let options = |mode, auto| EditValue::DisplayOptions { channel, mode, auto };

    ui.menu_image_button(scale_mode_icon(icons, &ctx, *scale_mode), |ui| {
        for mode in [ScaleMode::Linear, ScaleMode::Absolute, ScaleMode::Inverse] {
            if ui
                .add(egui::Button::image_and_text(
                    scale_mode_icon(icons, &ctx, mode),
                    scale_mode_name(mode),
                ))
                .on_hover_text(scale_mode_name(mode))
                .clicked()
            {
                let before = options(*scale_mode, *auto_minmax);
                *scale_mode = mode;
                *auto_minmax &= mode.auto_normalize_enabled();
                history.record(before, options(*scale_mode, *auto_minmax));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(format!("Pixel value display mode: {}", scale_mode_name(*scale_mode)));
    let normalize_enabled = scale_mode.auto_normalize_enabled();
    let locked = *auto_minmax && normalize_enabled;

    ui.separator();

    let original_spacing = ui.style().spacing.item_spacing;
    ui.style_mut().spacing.item_spacing = egui::vec2(0.0, 0.0);

    let mut tmp_min = *min_v;
    let mut tmp_max = *max_v;

    if locked {
        if let Some(channel) = channel {
            if scale_mode == &ScaleMode::Absolute {
                tmp_min = image.minmax().min_abs(channel);
                tmp_max = image.minmax().max_abs(channel);
            } else {
                tmp_min = image.minmax().min(channel);
                tmp_max = image.minmax().max(channel);
            }
        } else {
            if scale_mode == &ScaleMode::Absolute {
                tmp_min = image.minmax().total_min_abs();
                tmp_max = image.minmax().total_max_abs();
            } else {
                tmp_min = image.minmax().total_min();
                tmp_max = image.minmax().total_max();
            }
        }
    }

    ui.columns_sized(
        [
            Size::remainder(1.0),
            Size::exact(24.0),
            Size::remainder(1.0),
            Size::exact(original_spacing.x),
            Size::exact(16.0),
        ],
        |columns| {
            // Min control
            columns[0].add_enabled_ui(!locked, |ui| {
                let before = EditValue::DisplayBound(channel, Bound::Min, *min_v);
                let response = cancellable_number(switch!(locked => &mut tmp_min, &mut *min_v), |value| {
                    ui.add(egui::DragValue::new(value).speed(0.01).custom_parser(parse_number_expression))
                })
                .on_hover_text("Min value");
                let after = EditValue::DisplayBound(channel, Bound::Min, *min_v);
                history.observe(before, after.clone(), value_edit_active(&response));
                response.context_menu(|ui| {
                    if ui.button("Reset").clicked() {
                        *min_v = 0.0;
                        history.record(after, EditValue::DisplayBound(channel, Bound::Min, *min_v));
                        ui.close();
                    }
                });
            });

            // Swap min/max button
            if columns[1]
                .add_enabled_ui(!locked, |ui| ui.button("↔").on_hover_text("Switch min/max"))
                .inner
                .clicked()
            {
                let before = EditValue::DisplayRange {
                    channel,
                    bounds: [*min_v, *max_v],
                    auto: None,
                };
                std::mem::swap(min_v, max_v);
                history.record(
                    before,
                    EditValue::DisplayRange {
                        channel,
                        bounds: [*min_v, *max_v],
                        auto: None,
                    },
                );
            }

            // Max control
            columns[2].add_enabled_ui(!locked, |ui| {
                let before = EditValue::DisplayBound(channel, Bound::Max, *max_v);
                let response = cancellable_number(switch!(locked => &mut tmp_max, &mut *max_v), |value| {
                    ui.add(egui::DragValue::new(value).speed(0.01).custom_parser(parse_number_expression))
                })
                .on_hover_text("Max value");
                let after = EditValue::DisplayBound(channel, Bound::Max, *max_v);
                history.observe(before, after.clone(), value_edit_active(&response));
                response.context_menu(|ui| {
                    if ui.button("Reset").clicked() {
                        *max_v = 1.0;
                        history.record(after, EditValue::DisplayBound(channel, Bound::Max, *max_v));
                        ui.close();
                    }
                });
            });

            // Auto min/max toggle
            let auto_tip = if normalize_enabled {
                "Use min / max values of image for normalization"
            } else {
                "Auto min/max disabled for Inverse/Log modes"
            };
            columns[4].add_enabled_ui(normalize_enabled, |ui| {
                let before = options(*scale_mode, *auto_minmax);
                let response =
                    ui.toggle_icon(auto_minmax, icons.get_normalize(&ctx), "Auto Min/Max", Some(auto_tip), None);
                history.record(before, options(*scale_mode, *auto_minmax));
                if locked {
                    response.context_menu(|ui| {
                        if ui.button("Set current values as manual").clicked() {
                            let before = EditValue::DisplayRange {
                                channel,
                                bounds: [*min_v, *max_v],
                                auto: Some(*auto_minmax),
                            };
                            *min_v = tmp_min;
                            *max_v = tmp_max;
                            *auto_minmax = false;
                            history.record(
                                before,
                                EditValue::DisplayRange {
                                    channel,
                                    bounds: [*min_v, *max_v],
                                    auto: Some(false),
                                },
                            );
                            ui.close();
                        }
                    });
                }
            });
        },
    );
}

pub fn sidebar_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    baseline: f32,
    text: &str,
    trailing_fill: bool,
) -> egui::Response {
    let value_width = 56.0;
    let font_id = egui::TextStyle::Body.resolve(ui.style());
    let label_width = ["Offset", "Exposure", "Gamma", "Blend"]
        .into_iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(label.to_owned(), font_id.clone(), ui.visuals().text_color())
                .size()
                .x
        })
        .fold(0.0_f32, f32::max);
    // Keep the fields aligned and fit the full row inside the sidebar at any font scale.
    let reserved_width = value_width + label_width + 2.0 * ui.spacing().item_spacing.x;
    ui.spacing_mut().slider_width = (ui.available_width() - reserved_width).max(0.0);
    let mut response = cancellable_number(value, |value| {
        ui.add(
            CustomSlider::new(value, range)
                .value_width(value_width)
                .text(text)
                .leading_label_width(label_width)
                .step_by(0.01)
                .move_by(0.1)
                .smart_aim(false)
                .handle_shape(egui::style::HandleShape::Rect { aspect_ratio: 0.5 })
                .trailing_fill(trailing_fill)
                .trailing_start(f64::from(baseline))
                .trailing_color_pos(SLIDER_POSITIVE_FILL)
                .trailing_color_neg(SLIDER_NEGATIVE_FILL),
        )
    });
    let before_reset = *value;
    response.context_menu(|ui| {
        if ui.button("Reset").clicked() {
            *value = baseline;
            ui.close();
        }
    });
    if *value != before_reset {
        response.mark_changed();
    }
    response
}
