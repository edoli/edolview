use eframe::egui;

use crate::res::{COLOR_LABEL_PALETTE, RGB_CHANNEL_LABEL_COLORS};

const CHANNELS: &[&str] = &["R", "G", "B", "A"];

const CHANNEL_TOOLTIPS: &[&str] = &[
    "Toggle the red channel.",
    "Toggle the green channel.",
    "Toggle the blue channel.",
    "Toggle the alpha channel.",
];

fn color_label(ui: &egui::Ui) -> egui::WidgetText {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let mut label = egui::text::LayoutJob::default();
    for (letter, color) in ["C", "o", "l", "o", "r"].into_iter().zip(COLOR_LABEL_PALETTE) {
        label.append(letter, 0.0, egui::TextFormat::simple(font.clone(), color));
    }
    label.into()
}

pub fn channel_label(ui: &egui::Ui, index: i32, channels: i32) -> egui::WidgetText {
    match index {
        -1 if channels > 1 => color_label(ui),
        -1 => "Mono".into(),
        0..=2 => {
            let i = index as usize;
            egui::RichText::new(["Red", "Green", "Blue"][i])
                .color(RGB_CHANNEL_LABEL_COLORS[i])
                .into()
        }
        3 => "Alpha".into(),
        _ => format!("C{index}").into(),
    }
}

pub fn channel_toggle_ui(ui: &mut egui::Ui, channel: &mut [bool; 4], num_channels: usize) {
    ui.horizontal(|ui| {
        for c in 0..num_channels {
            let mut label = egui::RichText::new(CHANNELS[c]);
            if let Some(&color) = RGB_CHANNEL_LABEL_COLORS.get(c) {
                label = label.color(color);
            }
            ui.checkbox(&mut channel[c], label).on_hover_text(CHANNEL_TOOLTIPS[c]);
        }
    });
}
