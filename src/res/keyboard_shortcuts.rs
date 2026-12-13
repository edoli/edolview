use eframe::egui::{Key, KeyboardShortcut, ModifierNames, Modifiers};

type Ksc = KeyboardShortcut;

pub const IS_MAC: bool = cfg!(target_os = "macos");

pub const SELECT_ALL_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::A);
pub const SELECT_NONE_SC: Ksc = Ksc::new(Modifiers::NONE, Key::Escape);
pub const UNDO_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::Z);
pub const REDO_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::Y);
pub const REDO_ALTERNATE_SC: Ksc = Ksc::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);
pub const COPY_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::C);
pub const CUT_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::X);
pub const PASTE_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::V);
pub const OPEN_FILE_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::O);
pub const CLOSE_IMAGE_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::W);
pub const OPEN_FROM_CLIPBOARD_SC: Ksc = PASTE_SC;
pub const OPEN_FROM_CLIPBOARD_LEGACY_SC: Ksc = Ksc::new(Modifiers::CTRL.plus(Modifiers::SHIFT), Key::V);
pub const COPY_SHORTCUTS: &[Ksc] = &[
    COPY_SC,
    Ksc::new(Modifiers::NONE, Key::Copy),
    #[cfg(windows)]
    Ksc::new(Modifiers::CTRL, Key::Insert),
];
pub const CUT_SHORTCUTS: &[Ksc] = &[
    CUT_SC,
    Ksc::new(Modifiers::NONE, Key::Cut),
    #[cfg(windows)]
    Ksc::new(Modifiers::SHIFT, Key::Delete),
];
pub const PASTE_SHORTCUTS: &[Ksc] = &[
    PASTE_SC,
    Ksc::new(Modifiers::NONE, Key::Paste),
    #[cfg(windows)]
    Ksc::new(Modifiers::SHIFT, Key::Insert),
];
pub const SAVE_IMAGE_SC: Ksc = Ksc::new(Modifiers::COMMAND, Key::S);
pub const SIDEBAR_TOGGLE: Ksc = Ksc::new(Modifiers::COMMAND, Key::B);
pub const STATUSBAR_TOGGLE: Ksc = Ksc::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::B);
pub const ROI_PANEL_TOGGLE: Ksc = Ksc::new(Modifiers::NONE, Key::R);
pub const ROI_ADD: Ksc = Ksc::new(Modifiers::COMMAND, Key::R);
pub const ROI_PREV: Ksc = Ksc::new(Modifiers::NONE, Key::OpenBracket);
pub const ROI_NEXT: Ksc = Ksc::new(Modifiers::NONE, Key::CloseBracket);

pub const RESET_VIEW: Ksc = Ksc::new(Modifiers::NONE, Key::Home);

pub const FULLSCREEN_TOGGLE: Ksc = Ksc::new(Modifiers::NONE, Key::F11);

pub const ZOOM_IN: Ksc = Ksc::new(Modifiers::NONE, Key::Equals);
pub const ZOOM_OUT: Ksc = Ksc::new(Modifiers::NONE, Key::Minus);

pub const NAVIGATE_PREV: Ksc = Ksc::new(Modifiers::NONE, Key::ArrowLeft);
pub const NAVIGATE_NEXT: Ksc = Ksc::new(Modifiers::NONE, Key::ArrowRight);
pub const NAVIGATE_ASSET_PREV: Ksc = Ksc::new(Modifiers::NONE, Key::PageUp);
pub const NAVIGATE_ASSET_NEXT: Ksc = Ksc::new(Modifiers::NONE, Key::PageDown);
pub const NAVIGATE_ASSET_PREV_TAB: Ksc = Ksc::new(Modifiers::CTRL.plus(Modifiers::SHIFT), Key::Tab);
pub const NAVIGATE_ASSET_NEXT_TAB: Ksc = Ksc::new(Modifiers::CTRL, Key::Tab);
pub const ASSET_SECONDARY_CLICK_MODIFIERS: Modifiers = Modifiers::COMMAND;

const NUMBER_KEYS: [Key; 9] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
];

const fn numbered_shortcuts(modifiers: Modifiers) -> [Ksc; NUMBER_KEYS.len()] {
    let mut shortcuts = [Ksc::new(Modifiers::NONE, Key::Num0); NUMBER_KEYS.len()];
    let mut index = 0;
    while index < NUMBER_KEYS.len() {
        shortcuts[index] = Ksc::new(modifiers, NUMBER_KEYS[index]);
        index += 1;
    }
    shortcuts
}

pub const ROI_JUMP_SHORTCUTS: [Ksc; NUMBER_KEYS.len()] = numbered_shortcuts(Modifiers::NONE);
pub const PRESET_SAVE_SHORTCUTS: [Ksc; NUMBER_KEYS.len()] = numbered_shortcuts(Modifiers::COMMAND);
pub const PRESET_APPLY_SHORTCUTS: [Ksc; NUMBER_KEYS.len()] = numbered_shortcuts(Modifiers::ALT);

pub const MODIFIER_NAMES: ModifierNames = ModifierNames {
    is_short: false,
    alt: "Alt",
    ctrl: "Ctrl",
    shift: "Shift",
    mac_cmd: "⌘",
    mac_alt: "Option",
    concat: "+",
};

pub trait KeyboardShortcutExt {
    fn format_sys(&self) -> String;
}

impl KeyboardShortcutExt for KeyboardShortcut {
    fn format_sys(&self) -> String {
        self.format(&MODIFIER_NAMES, IS_MAC)
    }
}
