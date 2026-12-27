use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use eframe::egui;
use indexmap::IndexMap;

use crate::{
    model::{
        AssetType, ClipboardAsset, ComparisonAsset, ComparisonMode, FileAsset, Image, ImageData, Recti, SharedAsset,
        SocketInfo, SocketState, Statistics,
    },
    settings::BackgroundStyle,
    ui::gpu::ShaderParams,
    util::{
        math_ext::{vec2i, Vec2i},
        path_ext::list_colormaps,
    },
};

/// Runtime titlebar integration, reported by the active window backend.
/// Other UI components use this state instead of checking the operating system.
#[derive(Clone, Copy, Debug, Default)]
pub struct TitlebarState {
    pub is_integrated: bool,
    pub row_height: f32,
    /// Overlay width at the toolbar's left end, excluding spacing.
    pub leading_controls_width: f32,
    /// Inline window-control width at the toolbar's right end, excluding spacing.
    pub trailing_controls_width: f32,
}

impl TitlebarState {
    pub fn integrated(row_height: f32) -> Self {
        Self {
            is_integrated: true,
            row_height,
            ..Self::default()
        }
    }
}

pub struct AppState {
    pub path: Option<PathBuf>,
    pub asset: Option<SharedAsset>,
    pub asset_primary: Option<SharedAsset>,
    pub asset_secondary: Option<SharedAsset>,
    pub comparison_mode: ComparisonMode,
    pub comparison_blend: f32,
    pub comparison_notice: Option<String>,
    pub shader_params: ShaderParams,
    /// Image coordinates before crosshair snapping or conversion to a pixel index.
    pub cursor_pos: Option<egui::Pos2>,
    pub cursor_on_secondary: bool,
    pub marquee_rect: Recti,

    pub channel_index: i32,
    pub colormap_rgb: String,
    pub colormap_mono: String,
    pub colormap_rgb_list: Vec<String>,
    pub colormap_mono_list: Vec<String>,

    pub background_style: BackgroundStyle,
    pub is_show_pixel_value: bool,
    pub is_show_crosshair: bool,
    pub is_show_minimap: bool,
    pub is_show_sidebar: bool,
    pub is_show_statusbar: bool,
    pub titlebar: TitlebarState,

    // Copy behavior: when true, Ctrl+C copies marquee at original pixel size regardless of zoom.
    pub copy_use_original_size: bool,

    // File navigation + watcher
    pub file_nav: crate::model::FileNav,

    pub statistics: Statistics,

    pub socket_state: Arc<SocketState>,
    pub socket_info: Arc<Mutex<SocketInfo>>,

    pub assets: IndexMap<String, SharedAsset>,
}

impl AppState {
    pub const DEFAULT_COMPARISON_BLEND: f32 = 0.5;

    pub fn empty() -> Self {
        Self {
            path: None,
            asset: None,
            asset_primary: None,
            asset_secondary: None,
            comparison_mode: ComparisonMode::Diff,
            comparison_blend: Self::DEFAULT_COMPARISON_BLEND,
            comparison_notice: None,
            shader_params: ShaderParams::default(),
            cursor_pos: None,
            cursor_on_secondary: false,
            marquee_rect: Recti::ZERO,
            channel_index: -1,
            colormap_rgb: String::from("rgb"),
            colormap_mono: String::from("gray"),
            colormap_rgb_list: list_colormaps("rgb"),
            colormap_mono_list: list_colormaps("mono"),
            background_style: BackgroundStyle::default(),
            is_show_pixel_value: true,
            is_show_crosshair: false,
            is_show_minimap: true,
            is_show_sidebar: true,
            is_show_statusbar: true,
            titlebar: TitlebarState::default(),
            copy_use_original_size: true,
            file_nav: crate::model::FileNav::new(),
            statistics: Statistics::default(),
            socket_state: Arc::new(SocketState::new()),
            socket_info: Arc::new(Mutex::new(SocketInfo::new())),
            assets: IndexMap::new(),
        }
    }

    pub fn cursor_pixel_pos(&self) -> Option<Vec2i> {
        self.cursor_pos.map(|pos| vec2i(pos.x.floor() as i32, pos.y.floor() as i32))
    }

    pub fn apply_loaded_file_asset(&mut self, path: PathBuf, hash: String, image: ImageData) {
        let path_str = path.to_string_lossy().to_string();
        let asset: SharedAsset = Arc::new(FileAsset::new(path_str, hash.clone(), image));

        self.set_primary_asset(asset);
        // `set_primary_asset` syncs file navigation via `asset_primary.name()`.
        // Keep the concrete load path as the navigation source when the caller already has it.
        self.sync_file_navigation_for_path(&path);
    }

    pub fn set_file_asset_primary_by_hash_and_path(&mut self, hash: &str, path: &PathBuf) {
        self.set_asset_primary_by_hash(hash);
        // `set_asset_primary_by_hash` syncs file navigation from `asset_primary.name()`.
        // When a caller already has the resolved file path, prefer it as the authoritative source.
        self.sync_file_navigation_for_path(path);
    }

    fn sync_file_navigation_for_path(&mut self, path: &PathBuf) {
        self.path = Some(path.to_path_buf());

        #[cfg(debug_assertions)]
        let _timer_path = crate::util::timer::ScopedTimer::new("Path scan");

        // Refresh directory listing and select current index
        if let Some(dir) = path.parent() {
            if self.file_nav.check_is_current_dir(dir) {
                // Same directory, no need to refresh
                return;
            }
            self.file_nav.refresh_dir_listing_for(dir.to_path_buf());
            self.file_nav.select_index_for_path(path);
            let _ = self.file_nav.start_dir_watcher(dir.to_path_buf());
        } else {
            self.file_nav.clear();
        }
    }

    fn sync_primary_file_navigation(&mut self) {
        match self
            .asset_primary
            .as_ref()
            .map(|asset| (asset.asset_type(), asset.name().to_string()))
        {
            Some((AssetType::File, path)) => self.sync_file_navigation_for_path(&PathBuf::from(path)),
            _ => self.path = None,
        }
    }

    pub fn apply_loaded_clipboard_image(&mut self, image: ImageData) {
        self.set_primary_asset(Arc::new(ClipboardAsset::new(image)));
        self.file_nav.clear();
    }

    pub fn set_asset_primary_by_hash(&mut self, hash: &str) {
        self.asset_primary = self.assets.get(hash).cloned();
        self.sync_primary_file_navigation();

        self.update_asset();
        self.validate_marquee_rect();
    }

    pub fn set_primary_asset(&mut self, asset: SharedAsset) {
        let hash = asset.hash().to_string();

        self.assets.insert(hash.clone(), asset.clone());

        self.asset_primary = self.assets.get(&hash).cloned();
        self.sync_primary_file_navigation();

        self.update_asset();
        self.validate_marquee_rect();
    }

    pub fn set_asset_secondary_by_hash(&mut self, hash: &str) {
        self.asset_secondary = self.assets.get(hash).cloned();

        self.update_asset();
        self.validate_marquee_rect();
    }

    pub fn set_secondary_asset(&mut self, asset: Option<SharedAsset>) {
        if let Some(asset) = asset {
            let hash = asset.hash().to_string();

            self.assets.insert(hash.clone(), asset.clone());

            self.asset_secondary = self.assets.get(&hash).cloned();
        } else {
            self.asset_secondary = None;
        }

        self.update_asset();
        self.validate_marquee_rect();
    }

    pub fn reorder_asset_by_hash(&mut self, hash: &str, insertion_index: usize) -> bool {
        let len = self.assets.len();
        if len <= 1 || insertion_index > len {
            return false;
        }

        let Some(from_index) = self.assets.get_index_of(hash) else {
            return false;
        };

        let to_index = if insertion_index > from_index {
            insertion_index.saturating_sub(1)
        } else {
            insertion_index
        };

        if to_index >= len || to_index == from_index {
            return false;
        }

        self.assets.move_index(from_index, to_index);
        true
    }

    pub fn is_comparison(&self) -> bool {
        if let Some(asset) = &self.asset {
            asset.asset_type() == AssetType::Comparison
        } else {
            false
        }
    }

    pub fn is_diff(&self) -> bool {
        self.comparison_mode == ComparisonMode::Diff && self.is_comparison()
    }

    pub fn render_shader_params(&self) -> ShaderParams {
        let mut params = self.shader_params.clone();
        // The signed alpha difference is channel data, never opacity. Keep the user's preference.
        if self.is_diff() {
            params.use_alpha = false;
        }
        params
    }

    pub fn update_asset(&mut self) {
        self.comparison_notice = None;
        if self.comparison_mode != ComparisonMode::Split || self.asset_secondary.is_none() {
            self.cursor_on_secondary = false;
        }
        if let Some(asset_primary) = &self.asset_primary {
            if let Some(asset_secondary) = &self.asset_secondary {
                if asset_primary.hash() == asset_secondary.hash() {
                    self.asset = Some(asset_primary.clone());
                } else {
                    let primary_spec = asset_primary.image().spec();
                    let secondary_spec = asset_secondary.image().spec();
                    if primary_spec.width != secondary_spec.width || primary_spec.height != secondary_spec.height {
                        self.comparison_notice = Some(format!(
                            "Error: image size mismatch: primary is {}x{}, secondary is {}x{}.",
                            primary_spec.width, primary_spec.height, secondary_spec.width, secondary_spec.height
                        ));
                        self.cursor_on_secondary = false;
                        self.asset = None;
                        return;
                    }

                    // Different assets, create a comparison asset
                    let (comp_asset, comparison_notice) = ComparisonAsset::new(
                        asset_primary.clone(),
                        asset_secondary.clone(),
                        self.comparison_mode,
                        self.comparison_blend,
                    );
                    self.comparison_notice = comparison_notice;
                    self.asset = Some(Arc::new(comp_asset));
                }
            } else {
                self.asset = Some(asset_primary.clone());
            }

            if let Some(asset) = &self.asset {
                let num_channels = asset.image().spec().channels;

                if num_channels == 1 {
                    self.channel_index = -1;
                } else if self.channel_index >= num_channels {
                    self.channel_index = num_channels - 1;
                }

                crate::model::image::MEAN_PROCESSOR.precompute_async(asset.image());
            }
        } else {
            self.asset = None;
        }
    }

    pub fn clear_asset(&mut self) {
        self.asset = None;
        self.asset_primary = None;
        self.asset_secondary = None;
        self.comparison_notice = None;
        self.cursor_on_secondary = false;
        self.path = None;
        self.file_nav.clear();
        self.marquee_rect = Recti::ZERO;
    }

    pub fn retain_assets(&mut self, mut keep: impl FnMut(&str) -> bool) {
        let primary_hash = self.asset_primary.as_ref().map(|asset| asset.hash());
        let mut reached_primary = false;
        let mut retained_before_primary = 0;
        self.assets.retain(|hash, _| {
            reached_primary |= primary_hash == Some(hash.as_str());
            let retained = keep(hash);
            if retained && !reached_primary {
                retained_before_primary += 1;
            }
            retained
        });

        if primary_hash.is_some_and(|hash| !self.assets.contains_key(hash)) {
            // The first surviving row after the primary now follows all surviving rows before it.
            let replacement = self
                .assets
                .get_index(retained_before_primary)
                .or_else(|| self.assets.last())
                .map(|(hash, _)| hash.clone());
            if let Some(hash) = replacement {
                self.asset_secondary = None;
                self.reset_marquee_rect();
                self.set_asset_primary_by_hash(&hash);
            } else {
                self.clear_asset();
            }
        } else if self
            .asset_secondary
            .as_ref()
            .is_some_and(|asset| !self.assets.contains_key(asset.hash()))
        {
            self.set_secondary_asset(None);
        }
    }

    pub fn set_marquee_rect(&mut self, rect: Recti) {
        // check marquee rect exceed image bounds
        if let Some(asset) = &self.asset {
            let spec = asset.image().spec();
            let img_rect = Recti::from_min_size(vec2i(0, 0), vec2i(spec.width, spec.height));
            let r = rect.validate().intersect(img_rect);
            self.marquee_rect = r;
        } else {
            self.marquee_rect = Recti::ZERO;
        }
    }

    pub fn validate_marquee_rect(&mut self) {
        if let Some(asset) = &self.asset {
            let spec = asset.image().spec();
            let img_rect = Recti::from_min_size(vec2i(0, 0), vec2i(spec.width, spec.height));
            self.marquee_rect = self.marquee_rect.validate().intersect(img_rect);
        } else {
            self.marquee_rect = Recti::ZERO;
        }
    }

    pub fn reset_marquee_rect(&mut self) {
        self.marquee_rect = Recti::ZERO;
    }

    pub fn navigate_asset_next(&mut self) -> bool {
        let Some(current_hash) = self.asset_primary.as_ref().map(|asset| asset.hash().to_string()) else {
            return false;
        };
        if self.assets.is_empty() {
            return false;
        }

        let Some(current_index) = self.assets.get_index_of(&current_hash) else {
            return false;
        };
        let next_index = (current_index + 1) % self.assets.len();
        let Some((next_hash, _)) = self.assets.get_index(next_index) else {
            return false;
        };
        let next_hash = next_hash.clone();

        if next_hash == current_hash {
            return false;
        }

        self.set_asset_primary_by_hash(&next_hash);
        true
    }

    pub fn navigate_asset_prev(&mut self) -> bool {
        let Some(current_hash) = self.asset_primary.as_ref().map(|asset| asset.hash().to_string()) else {
            return false;
        };
        if self.assets.is_empty() {
            return false;
        }

        let Some(current_index) = self.assets.get_index_of(&current_hash) else {
            return false;
        };
        let prev_index = if current_index == 0 {
            self.assets.len() - 1
        } else {
            current_index - 1
        };
        let Some((prev_hash, _)) = self.assets.get_index(prev_index) else {
            return false;
        };
        let prev_hash = prev_hash.clone();

        if prev_hash == current_hash {
            return false;
        }

        self.set_asset_primary_by_hash(&prev_hash);
        true
    }

    pub fn process_watcher_events(&mut self) {
        self.file_nav.process_watcher_events();
        // Keep current index in sync when list commits
        if let Some(cur_path) = self.path.clone() {
            // Ensures index stays aligned if list changed.
            self.file_nav.select_index_for_path(&cur_path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ImageSpec, PixelType};

    #[test]
    fn diff_keeps_alpha_data_and_restores_the_opacity_preference() {
        let rgba = |alpha| {
            let spec = ImageSpec::new(1, 1, 4, PixelType::F32);
            let image = ImageData::from_f32(spec, vec![1.0, 0.0, 0.0, alpha]).unwrap();
            Arc::new(ClipboardAsset::new(image))
        };
        let mut state = AppState::empty();
        state.set_primary_asset(rgba(0.25));
        assert!(state.render_shader_params().use_alpha);
        state.set_secondary_asset(Some(rgba(0.75)));

        for preference in [true, false] {
            state.shader_params.use_alpha = preference;
            for mode in [ComparisonMode::Diff, ComparisonMode::Blend, ComparisonMode::Split] {
                state.comparison_mode = mode;
                state.update_asset();
                assert_eq!(
                    state.render_shader_params().use_alpha,
                    preference && mode != ComparisonMode::Diff
                );
                assert_eq!(state.shader_params.use_alpha, preference);
                if mode == ComparisonMode::Diff {
                    let image = state.asset.as_ref().unwrap().image();
                    assert_eq!(image.get_pixel_at(0, 0).unwrap()[3], -0.5);
                }
            }
        }
    }
}
