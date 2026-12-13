//! Button Prompts System (PlayStation, Xbox, Keyboard)

use crate::{PromptStyle, KeyCode};

/// Prompt renderer - converts KeyCode to display string based on prompt style
pub struct PromptRenderer {
    style: PromptStyle,
}

impl PromptRenderer {
    pub fn new(style: PromptStyle) -> Self {
        Self { style }
    }

    pub fn set_style(&mut self, style: PromptStyle) {
        self.style = style;
    }

    pub fn render(&self, key: KeyCode) -> String {
        match self.style {
            PromptStyle::Keys => self.render_keys(key),
            PromptStyle::PlayStation => self.render_playstation(key),
            PromptStyle::Xbox => self.render_xbox(key),
            PromptStyle::Auto => self.render_auto(key),
        }
    }

    fn render_keys(&self, key: KeyCode) -> String {
        match key {
            KeyCode::A => "A".into(),
            KeyCode::B => "B".into(),
            KeyCode::C => "C".into(),
            KeyCode::D => "D".into(),
            KeyCode::E => "E".into(),
            KeyCode::F => "F".into(),
            KeyCode::G => "G".into(),
            KeyCode::H => "H".into(),
            KeyCode::I => "I".into(),
            KeyCode::J => "J".into(),
            KeyCode::K => "K".into(),
            KeyCode::L => "L".into(),
            KeyCode::M => "M".into(),
            KeyCode::N => "N".into(),
            KeyCode::O => "O".into(),
            KeyCode::P => "P".into(),
            KeyCode::Q => "Q".into(),
            KeyCode::R => "R".into(),
            KeyCode::S => "S".into(),
            KeyCode::T => "T".into(),
            KeyCode::U => "U".into(),
            KeyCode::V => "V".into(),
            KeyCode::W => "W".into(),
            KeyCode::X => "X".into(),
            KeyCode::Y => "Y".into(),
            KeyCode::Z => "Z".into(),
            KeyCode::D0 => "0".into(),
            KeyCode::D1 => "1".into(),
            KeyCode::D2 => "2".into(),
            KeyCode::D3 => "3".into(),
            KeyCode::D4 => "4".into(),
            KeyCode::D5 => "5".into(),
            KeyCode::D6 => "6".into(),
            KeyCode::D7 => "7".into(),
            KeyCode::D8 => "8".into(),
            KeyCode::D9 => "9".into(),
            KeyCode::F1 => "F1".into(),
            KeyCode::F2 => "F2".into(),
            KeyCode::F3 => "F3".into(),
            KeyCode::F4 => "F4".into(),
            KeyCode::F5 => "F5".into(),
            KeyCode::F6 => "F6".into(),
            KeyCode::F7 => "F7".into(),
            KeyCode::F8 => "F8".into(),
            KeyCode::F9 => "F9".into(),
            KeyCode::F10 => "F10".into(),
            KeyCode::F11 => "F11".into(),
            KeyCode::F12 => "F12".into(),
            KeyCode::Escape => "Esc".into(),
            KeyCode::Tab => "Tab".into(),
            KeyCode::Space => "Space".into(),
            KeyCode::Shift => "Shift".into(),
            KeyCode::Ctrl => "Ctrl".into(),
            KeyCode::Alt => "Alt".into(),
            KeyCode::CapsLock => "Caps".into(),
            KeyCode::Left => "←".into(),
            KeyCode::Right => "→".into(),
            KeyCode::Up => "↑".into(),
            KeyCode::Down => "↓".into(),
            KeyCode::Enter => "Enter".into(),
            KeyCode::Backspace => "Bksp".into(),
            KeyCode::Delete => "Del".into(),
            KeyCode::Insert => "Ins".into(),
            KeyCode::Home => "Home".into(),
            KeyCode::End => "End".into(),
            KeyCode::PageUp => "PgUp".into(),
            KeyCode::PageDown => "PgDn".into(),
            KeyCode::MouseLeft => "LMB".into(),
            KeyCode::MouseRight => "RMB".into(),
            KeyCode::MouseMiddle => "MMB".into(),
            KeyCode::MouseX1 => "M4".into(),
            KeyCode::MouseX2 => "M5".into(),
            KeyCode::MouseWheelUp => "Whl↑".into(),
            KeyCode::MouseWheelDown => "Whl↓".into(),
            _ => format!("{:?}", key),
        }
    }

    fn render_playstation(&self, key: KeyCode) -> String {
        match key {
            KeyCode::PadA => "✕".into(),
            KeyCode::PadB => "○".into(),
            KeyCode::PadX => "□".into(),
            KeyCode::PadY => "△".into(),
            KeyCode::PadLB => "L1".into(),
            KeyCode::PadRB => "R1".into(),
            KeyCode::PadLT => "L2".into(),
            KeyCode::PadRT => "R2".into(),
            KeyCode::PadLS => "L3".into(),
            KeyCode::PadRS => "R3".into(),
            KeyCode::PadStart => "Options".into(),
            KeyCode::PadBack => "Create".into(),
            KeyCode::PadUp => "↑".into(),
            KeyCode::PadDown => "↓".into(),
            KeyCode::PadLeft => "←".into(),
            KeyCode::PadRight => "→".into(),
            KeyCode::MouseLeft => "LMB".into(),
            KeyCode::MouseRight => "RMB".into(),
            KeyCode::MouseMiddle => "MMB".into(),
            KeyCode::Shift => "Shift".into(),
            KeyCode::Ctrl => "Ctrl".into(),
            KeyCode::Alt => "Alt".into(),
            KeyCode::Space => "Space".into(),
            KeyCode::Tab => "Tab".into(),
            KeyCode::Enter => "Enter".into(),
            KeyCode::Escape => "Esc".into(),
            KeyCode::F1 => "F1".into(),
            KeyCode::F2 => "F2".into(),
            KeyCode::F3 => "F3".into(),
            KeyCode::F4 => "F4".into(),
            KeyCode::F5 => "F5".into(),
            KeyCode::F6 => "F6".into(),
            KeyCode::F7 => "F7".into(),
            KeyCode::F8 => "F8".into(),
            KeyCode::F9 => "F9".into(),
            KeyCode::F10 => "F10".into(),
            _ => self.render_keys(key),
        }
    }

    fn render_xbox(&self, key: KeyCode) -> String {
        match key {
            KeyCode::PadA => "A".into(),
            KeyCode::PadB => "B".into(),
            KeyCode::PadX => "X".into(),
            KeyCode::PadY => "Y".into(),
            KeyCode::PadLB => "LB".into(),
            KeyCode::PadRB => "RB".into(),
            KeyCode::PadLT => "LT".into(),
            KeyCode::PadRT => "RT".into(),
            KeyCode::PadLS => "LS".into(),
            KeyCode::PadRS => "RS".into(),
            KeyCode::PadStart => "Start".into(),
            KeyCode::PadBack => "Back".into(),
            KeyCode::PadUp => "↑".into(),
            KeyCode::PadDown => "↓".into(),
            KeyCode::PadLeft => "←".into(),
            KeyCode::PadRight => "→".into(),
            KeyCode::MouseLeft => "LMB".into(),
            KeyCode::MouseRight => "RMB".into(),
            KeyCode::MouseMiddle => "MMB".into(),
            KeyCode::Shift => "Shift".into(),
            KeyCode::Ctrl => "Ctrl".into(),
            KeyCode::Alt => "Alt".into(),
            KeyCode::Space => "Space".into(),
            KeyCode::Tab => "Tab".into(),
            KeyCode::Enter => "Enter".into(),
            KeyCode::Escape => "Esc".into(),
            KeyCode::F1 => "F1".into(),
            KeyCode::F2 => "F2".into(),
            KeyCode::F3 => "F3".into(),
            KeyCode::F4 => "F4".into(),
            KeyCode::F5 => "F5".into(),
            KeyCode::F6 => "F6".into(),
            KeyCode::F7 => "F7".into(),
            KeyCode::F8 => "F8".into(),
            KeyCode::F9 => "F9".into(),
            KeyCode::F10 => "F10".into(),
            _ => self.render_keys(key),
        }
    }

    fn render_auto(&self, key: KeyCode) -> String {
        // Auto-detect based on key type
        match key {
            KeyCode::PadA | KeyCode::PadB | KeyCode::PadX | KeyCode::PadY |
            KeyCode::PadLB | KeyCode::PadRB | KeyCode::PadLT | KeyCode::PadRT |
            KeyCode::PadLS | KeyCode::PadRS | KeyCode::PadStart | KeyCode::PadBack |
            KeyCode::PadUp | KeyCode::PadDown | KeyCode::PadLeft | KeyCode::PadRight => {
                self.render_playstation(key)
            }
            _ => self.render_keys(key),
        }
    }
}

/// Prompt texture atlas for in-game rendering
pub struct PromptAtlas {
    // Would contain GPU textures for each prompt
    // For now, just string mapping
}

impl PromptAtlas {
    pub fn new() -> Self {
        Self {}
    }

    pub fn get_texture(&self, _key: KeyCode, _style: PromptStyle) -> Option<u32> {
        // Return texture ID
        None
    }
}