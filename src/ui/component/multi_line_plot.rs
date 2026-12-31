use eframe::egui::epaint::Shape;
use eframe::egui::{Color32, Layout, Pos2, Sense, Stroke, Ui, Vec2};

use super::{plot_hover::draw_plot_hover, CopyExport, ExportAction, SaveExport};
use crate::res::{MULTI_LINE_PLOT_COLORS, PLOT_GRID_STROKE, PLOT_LABEL_COLORS};
use crate::util::series::{build_indexed_csv, channel_label, SeriesRef};
#[cfg(debug_assertions)]
use crate::util::timer::ScopedTimer;

#[derive(Clone)]
struct MultiLineHoverState {
    ds_idx: usize,
    text: String,
    lines: Vec<(String, Color32)>,
}

// Downsampling using average within each step
#[inline]
fn downsample_avg(xs: &[f64], step: usize) -> Vec<f64> {
    if step <= 1 {
        return xs.to_vec();
    }
    let mut out = Vec::with_capacity(xs.len().div_ceil(step));
    let mut i = 0;
    while i < xs.len() {
        let end = (i + step).min(xs.len());
        let mut sum = 0.0;
        let mut cnt = 0usize;
        for v in &xs[i..end] {
            sum += *v;
            cnt += 1;
        }
        out.push(sum / (cnt as f64));
        i += step;
    }
    out
}

fn percentile(values: &mut [f64], percent: f64) -> f64 {
    let rank = percent.clamp(0.0, 100.0) / 100.0 * (values.len() - 1) as f64;
    let index = rank.floor() as usize;
    let (_, lower, upper) = values.select_nth_unstable_by(index, f64::total_cmp);
    let fraction = rank.fract();
    if fraction == 0.0 {
        *lower
    } else {
        let next = upper.iter().copied().min_by(f64::total_cmp).unwrap();
        *lower * (1.0 - fraction) + next * fraction
    }
}

fn plot_y_bounds(series: &[Option<Vec<f64>>], percentiles: [f64; 2]) -> (f64, f64) {
    let (mut y_min, mut y_max) = (f64::INFINITY, f64::NEG_INFINITY);
    if percentiles == [0.0, 100.0] {
        // Use the visible extrema directly for the full range.
        for &value in series.iter().flatten().flatten() {
            y_min = y_min.min(value);
            y_max = y_max.max(value);
        }
    } else {
        // Work on visible plot samples, already bounded by the plot's pixel width.
        // Rank selection avoids sorting full image rows/columns on every drag.
        let mut values: Vec<_> = series.iter().flatten().flatten().copied().filter(|v| v.is_finite()).collect();
        if !values.is_empty() {
            y_min = percentile(&mut values, percentiles[0]);
            y_max = percentile(&mut values, percentiles[1]);
        }
    }
    if !y_min.is_finite() || !y_max.is_finite() {
        y_min = 0.0;
        y_max = 1.0;
    }
    if (y_max - y_min).abs() < f64::EPSILON {
        y_max += 1.0;
    }
    // Leave about 5 points above and below the data in the 100-point plot.
    let padding = 0.06 * (y_max - y_min);
    (y_min - padding, y_max + padding)
}

pub fn draw_multi_line_plot(
    ui: &mut Ui,
    desired_size: Vec2,
    series: SeriesRef<'_, f64>,
    mask: &[bool],
    percentiles: [f64; 2],
    alpha_scale: f64,
    position_label: &'static str,
    position_offset: i32,
) -> Option<ExportAction> {
    #[cfg(debug_assertions)]
    let _timer = ScopedTimer::new("ui.multi_line_plot.draw");

    if series.is_empty() || series.first_len() == 0 {
        ui.allocate_ui_with_layout(
            desired_size,
            Layout::centered_and_justified(eframe::egui::Direction::LeftToRight),
            |ui| {
                ui.label("No data to display.");
            },
        );
        return None;
    }

    let orig_len = series.first_len();

    // Allocate the plotting area first so downsampling density can follow the actual on-screen pixel width.
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
    let mut export_action = None;

    let pixels_per_point = ui.ctx().pixels_per_point();
    let max_points = ((rect.width() * pixels_per_point).round() as usize).max(2);
    let step: usize = if orig_len <= max_points {
        1
    } else {
        // ceil(orig_len / max_points)
        orig_len.div_ceil(max_points)
    };

    // Downsample all series according to mask
    let mut ds_series: Vec<Option<Vec<f64>>> = Vec::with_capacity(series.len());
    for (i, ys) in series.iter().enumerate() {
        if mask[i] {
            ds_series.push(Some(downsample_avg(ys, step)));
        } else {
            ds_series.push(None);
        }
    }

    // Find length of downsampled series
    let ds_len_opt = ds_series.iter().find_map(|opt| opt.as_ref().map(|v| v.len()));
    let Some(ds_len) = ds_len_opt else {
        ui.allocate_ui_with_layout(
            desired_size,
            Layout::centered_and_justified(eframe::egui::Direction::LeftToRight),
            |ui| ui.label("No visible series."),
        );
        return None;
    };
    if ds_len < 2 {
        ui.allocate_ui_with_layout(
            desired_size,
            Layout::centered_and_justified(eframe::egui::Direction::LeftToRight),
            |ui| ui.label("Not enough points."),
        );
        return None;
    }

    let painter = ui.painter_at(rect);

    let (y_min, y_max) = plot_y_bounds(&ds_series, percentiles);

    let to_screen = |i: usize, y: f64| -> Pos2 {
        let x = i as f32 / (ds_len - 1) as f32;
        let y = (y - y_min) / (y_max - y_min);

        Pos2 {
            x: rect.left() + x * rect.width(),
            y: rect.bottom() - y as f32 * rect.height(),
        }
    };

    let colors = MULTI_LINE_PLOT_COLORS;

    // Draw background grid
    {
        let stroke = PLOT_GRID_STROKE;

        let num_row = (rect.height() / 32.0).ceil() as usize;
        let num_col = (rect.width() / 32.0).ceil() as usize;

        // Horizontal lines
        for i in 0..=num_row {
            let y = rect.top() + (i as f32 / num_row as f32) * (rect.height() - 2.0) + 1.0;
            painter.line_segment(
                [
                    Pos2 {
                        x: rect.left() + 1.0,
                        y,
                    },
                    Pos2 {
                        x: rect.right() + 1.0,
                        y,
                    },
                ],
                stroke,
            );
        }

        // Vertical lines
        for i in 0..=num_col {
            let x = rect.left() + (i as f32 / num_col as f32) * (rect.width() - 2.0) + 1.0;
            painter.line_segment(
                [
                    Pos2 { x, y: rect.top() + 1.0 },
                    Pos2 {
                        x,
                        y: rect.bottom() + 1.0,
                    },
                ],
                stroke,
            );
        }
    }

    for (i, opt) in ds_series.iter().enumerate() {
        if let Some(ys) = opt.as_ref() {
            let color = colors[i % colors.len()];
            let stroke = Stroke::new(1.0, color);
            // Tessellate one continuous path so fractional DPI does not expose
            // anti-aliased seams between independently rounded short segments.
            let points = ys.iter().enumerate().map(|(x, &y)| to_screen(x, y)).collect();
            painter.add(Shape::line(points, stroke));
        }
    }

    let hover_state_id = response.id.with("hovered_state");
    let context_menu_open = response.context_menu_opened();

    // Hover interactivity: vertical dashed cursor line and tooltip with x/value(s)
    let hover_state = if context_menu_open {
        ui.ctx().data(|data| data.get_temp::<MultiLineHoverState>(hover_state_id))
    } else if let Some(mouse_pos) = response.hover_pos() {
        if rect.contains(mouse_pos) {
            let x_norm = ((mouse_pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            // Snap to nearest downsampled index
            let ds_idx =
                ((x_norm * (ds_len.saturating_sub(1) as f32)).round() as usize).clamp(0, ds_len.saturating_sub(1));
            // Map snapped downsample index back to approximate original center index for display
            let approx_orig_idx = (ds_idx.saturating_mul(step) + step / 2).min(orig_len.saturating_sub(1));

            // Prepare tooltip lines: first x, then each visible series value
            let mut lines: Vec<(String, Color32)> = Vec::new();
            let absolute_idx = position_offset + approx_orig_idx as i32;
            lines.push((
                format!("{position_label}: {} ({absolute_idx})", approx_orig_idx),
                Color32::WHITE,
            ));
            let total_channels = series.len();
            for (i, opt) in ds_series.iter().enumerate() {
                if !mask.get(i).copied().unwrap_or(false) {
                    continue;
                }
                let color = PLOT_LABEL_COLORS[i % PLOT_LABEL_COLORS.len()];
                if let Some(ys) = opt.as_ref() {
                    let val = ys.get(ds_idx).copied().unwrap_or(f64::NAN) * alpha_scale;
                    lines.push((format!("{}: {:.4}", channel_label(i, total_channels), val), color));
                }
            }
            Some(MultiLineHoverState {
                ds_idx,
                text: lines.iter().map(|(text, _)| text.as_str()).collect::<Vec<_>>().join("\n"),
                lines,
            })
        } else {
            None
        }
    } else {
        None
    };

    if let Some(hover_state) = hover_state.as_ref() {
        let ds_idx = hover_state.ds_idx;
        let lines = &hover_state.lines;

        let x = rect.left() + (ds_idx as f32 / (ds_len.saturating_sub(1) as f32)) * rect.width();
        draw_plot_hover(&painter, rect, x, &response, lines, |_| {});
        ui.ctx().data_mut(|data| data.insert_temp(hover_state_id, hover_state.clone()));
    }

    response.context_menu(|ui| {
        if ui.button("Copy Hovered Data").clicked() {
            let hover_state = hover_state
                .clone()
                .or_else(|| ui.ctx().data(|data| data.get_temp::<MultiLineHoverState>(hover_state_id)));
            if let Some(hover_state) = hover_state {
                export_action = Some(ExportAction::Copy(CopyExport {
                    title: "hovered plot data",
                    text: hover_state.text,
                }));
            }
            ui.close();
        }
        ui.separator();
        if ui.button("Copy Data (CSV)").clicked() {
            export_action = Some(ExportAction::Copy(CopyExport {
                title: "plot data",
                text: build_indexed_csv(
                    position_label,
                    Some(&format!("{position_label}_absolute")),
                    Some(position_offset),
                    &series.scaled(alpha_scale),
                    mask,
                ),
            }));
            ui.close();
        }
        if ui.button("Save Data as CSV...").clicked() {
            export_action = Some(ExportAction::Save(SaveExport {
                title: "plot data",
                suggested_file_name: "multi-line-plot.csv",
                text: build_indexed_csv(
                    position_label,
                    Some(&format!("{position_label}_absolute")),
                    Some(position_offset),
                    &series.scaled(alpha_scale),
                    mask,
                ),
            }));
            ui.close();
        }
    });

    export_action
}

#[cfg(test)]
mod percentile_tests {
    use super::plot_y_bounds;

    fn assert_bounds(actual: (f64, f64), expected: (f64, f64)) {
        assert!((actual.0 - expected.0).abs() < 1e-10, "{actual:?} != {expected:?}");
        assert!((actual.1 - expected.1).abs() < 1e-10, "{actual:?} != {expected:?}");
    }

    #[test]
    fn full_range_pads_both_extrema_by_six_percent() {
        let data = [Some(vec![100.0, 0.0, 10.0, 20.0]), None];
        assert_bounds(plot_y_bounds(&data, [0.0, 100.0]), (-6.0, 106.0));
    }

    #[test]
    fn upper_handle_at_fifty_percent_uses_median() {
        let data = [Some(vec![100.0, 0.0]), None, Some(vec![10.0, 20.0])];
        assert_bounds(plot_y_bounds(&data, [0.0, 50.0]), (-0.9, 15.9));
    }

    #[test]
    fn both_handles_interpolate_percentiles_across_visible_channels() {
        let data = [Some(vec![100.0, 0.0]), None, Some(vec![10.0, 20.0])];
        assert_bounds(plot_y_bounds(&data, [25.0, 75.0]), (5.55, 41.95));
    }

    #[test]
    fn trimmed_range_ignores_nonfinite_samples_and_handles_empty_data() {
        let data = [Some(vec![f64::NAN, f64::NEG_INFINITY, 0.0, 10.0, f64::INFINITY])];
        assert_bounds(plot_y_bounds(&data, [10.0, 90.0]), (0.52, 9.48));
        assert_bounds(plot_y_bounds(&data, [0.0, 100.0]), (-0.06, 1.06));
        assert_bounds(plot_y_bounds(&[None, Some(vec![])], [10.0, 90.0]), (-0.06, 1.06));
    }

    #[test]
    fn coincident_handles_and_constant_data_keep_a_nonzero_scale() {
        assert_bounds(plot_y_bounds(&[Some(vec![5.0, 5.0])], [50.0, 50.0]), (4.94, 6.06));
        assert_bounds(plot_y_bounds(&[Some(vec![5.0])], [0.0, 100.0]), (4.94, 6.06));
    }
}
