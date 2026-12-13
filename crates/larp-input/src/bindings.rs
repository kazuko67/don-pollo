//! Key Bindings and Input Mapping

use crate::KeyCode;
use std::collections::HashMap;

/// Default key bindings for different contexts
pub fn get_default_on_foot_bindings() -> HashMap<String, Vec<KeyCode>> {
    let mut m = HashMap::new();
    m.insert("move_forward".into(), vec![KeyCode::W]);
    m.insert("move_back".into(), vec![KeyCode::S]);
    m.insert("move_left".into(), vec![KeyCode::A]);
    m.insert("move_right".into(), vec![KeyCode::D]);
    m.insert("sprint".into(), vec![KeyCode::Shift]);
    m.insert("crouch".into(), vec![KeyCode::Ctrl]);
    m.insert("jump".into(), vec![KeyCode::Space]);
    m.insert("reload".into(), vec![KeyCode::R]);
    m.insert("cover".into(), vec![KeyCode::Q]);
    m.insert("aim".into(), vec![KeyCode::MouseRight]);
    m.insert("fire".into(), vec![KeyCode::MouseLeft]);
    m.insert("alt_fire".into(), vec![KeyCode::MouseMiddle]);
    m.insert("weapon_wheel".into(), vec![KeyCode::Tab]);
    m.insert("melee".into(), vec![KeyCode::F]);
    m.insert("interact".into(), vec![KeyCode::E]);
    m.insert("toggle_fov".into(), vec![KeyCode::F7]);
    m.insert("toggle_cursor".into(), vec![KeyCode::F6]);
    m.insert("first_person".into(), vec![KeyCode::F7]);
    m.insert("aim_sens_down".into(), vec![KeyCode::Oem4]); // [
    m.insert("aim_sens_up".into(), vec![KeyCode::Oem6]);   // ]
    m.insert("perf_hud".into(), vec![KeyCode::F9]);
    m.insert("settings".into(), vec![KeyCode::F10]);
    m.insert("borderless".into(), vec![KeyCode::Alt, KeyCode::Enter]);
    m
}

pub fn get_default_driving_bindings() -> HashMap<String, Vec<KeyCode>> {
    let mut m = HashMap::new();
    m.insert("vehicle_accelerate".into(), vec![KeyCode::W]);
    m.insert("vehicle_brake".into(), vec![KeyCode::S]);
    m.insert("vehicle_steer_left".into(), vec![KeyCode::A]);
    m.insert("vehicle_steer_right".into(), vec![KeyCode::D]);
    m.insert("vehicle_handbrake".into(), vec![KeyCode::Space]);
    m.insert("vehicle_horn".into(), vec![KeyCode::E]);
    m.insert("vehicle_camera".into(), vec![KeyCode::MouseRight]);
    m.insert("vehicle_driveby".into(), vec![KeyCode::MouseLeft]);
    m.insert("vehicle_cam_auto".into(), vec![KeyCode::F8]);
    m
}

pub fn get_default_boat_bindings() -> HashMap<String, Vec<KeyCode>> {
    let mut m = HashMap::new();
    m.insert("boat_accelerate".into(), vec![KeyCode::W]);
    m.insert("boat_brake".into(), vec![KeyCode::S]);
    m.insert("boat_steer_left".into(), vec![KeyCode::A]);
    m.insert("boat_steer_right".into(), vec![KeyCode::D]);
    m.insert("boat_camera".into(), vec![KeyCode::MouseRight]);
    m
}

pub fn get_default_aircraft_bindings() -> HashMap<String, Vec<KeyCode>> {
    let mut m = HashMap::new();
    m.insert("aircraft_pitch_up".into(), vec![KeyCode::S]);
    m.insert("aircraft_pitch_down".into(), vec![KeyCode::W]);
    m.insert("aircraft_roll_left".into(), vec![KeyCode::A]);
    m.insert("aircraft_roll_right".into(), vec![KeyCode::D]);
    m.insert("aircraft_yaw_left".into(), vec![KeyCode::Q]);
    m.insert("aircraft_yaw_right".into(), vec![KeyCode::E]);
    m.insert("aircraft_throttle_up".into(), vec![KeyCode::Shift]);
    m.insert("aircraft_throttle_down".into(), vec![KeyCode::Ctrl]);
    m.insert("aircraft_camera".into(), vec![KeyCode::MouseRight]);
    m
}

/// Button prompt strings for different prompt styles
pub fn get_prompt_string(key: KeyCode, style: crate::PromptStyle) -> String {
    match style {
        crate::PromptStyle::Keys => format!("{:?}", key),
        crate::PromptStyle::PlayStation => get_ps_prompt(key),
        crate::PromptStyle::Xbox => get_xbox_prompt(key),
        crate::PromptStyle::Auto => get_ps_prompt(key), // Default to PS
    }
}

fn get_ps_prompt(key: KeyCode) -> String {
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
        KeyCode::F11 => "F11".into(),
        KeyCode::F12 => "F12".into(),
        _ => format!("{:?}", key),
    }
}

fn get_xbox_prompt(key: KeyCode) -> String {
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
        KeyCode::F11 => "F11".into(),
        KeyCode::F12 => "F12".into(),
        _ => format!("{:?}", key),
    }
}