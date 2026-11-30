use eframe::egui;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSView, NSWindowButton};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::model::TitlebarState;

const DEFAULT_ROW_HEIGHT: f32 = 28.0;
const DEFAULT_CONTROLS_WIDTH: f32 = 76.0;

pub(super) fn state(frame: &eframe::Frame, ctx: &egui::Context) -> TitlebarState {
    if ctx.input(|input| input.viewport().fullscreen.unwrap_or(false)) {
        return TitlebarState::integrated(DEFAULT_ROW_HEIGHT);
    }

    // AppKit uses native points. egui points also include the app's zoom factor.
    let zoom = ctx.zoom_factor();
    let (width, height) = traffic_light_area(frame).unwrap_or((DEFAULT_CONTROLS_WIDTH, DEFAULT_ROW_HEIGHT));
    TitlebarState {
        leading_controls_width: (width / zoom).ceil(),
        ..TitlebarState::integrated((height / zoom).ceil())
    }
}

fn traffic_light_area(frame: &eframe::Frame) -> Option<(f32, f32)> {
    let _main_thread = MainThreadMarker::new()?;
    let handle = frame.window_handle().ok()?;
    let RawWindowHandle::AppKit(app_kit) = handle.as_raw() else {
        return None;
    };
    // SAFETY: the borrowed AppKit window handle exposes a live NSView. This runs on the main
    // thread and the reference is used only while the handle is valid.
    let view = unsafe { app_kit.ns_view.cast::<NSView>().as_ref() };
    let window = view.window()?;
    let bounds = view.bounds();
    let flipped = view.isFlipped();

    let mut width = 0.0_f64;
    let mut height = 0.0_f64;
    for kind in [
        NSWindowButton::CloseButton,
        NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton,
    ] {
        let Some(button) = window.standardWindowButton(kind) else {
            continue;
        };
        if button.isHiddenOrHasHiddenAncestor() {
            continue;
        }
        let rect = button.convertRect_toView(button.bounds(), Some(view));
        let center_y = if flipped {
            rect.origin.y + rect.size.height / 2.0 - bounds.origin.y
        } else {
            bounds.origin.y + bounds.size.height - (rect.origin.y + rect.size.height / 2.0)
        };
        width = width.max(rect.origin.x + rect.size.width - bounds.origin.x);
        // Center the toolbar row on the native buttons.
        height = height.max(2.0 * center_y);
    }
    (width > 0.0 && height > 0.0).then_some((width as f32, height as f32))
}
