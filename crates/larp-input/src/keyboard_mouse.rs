//! Keyboard & Mouse Raw Input with Context-Aware Controls

use crate::{InputState, KeyCode, InputContext};
use glam::Vec2;

/// Context-aware input mapper
pub struct ContextMapper {
    current_context: InputContext,
    sensitivity: f32,
    invert_y: bool,
}

impl ContextMapper {
    pub fn new() -> Self {
        Self {
            current_context: InputContext::OnFoot,
            sensitivity: 1.0,
            invert_y: false,
        }
    }

    pub fn set_context(&mut self, context: InputContext) {
        self.current_context = context;
    }

    pub fn set_sensitivity(&mut self, sens: f32) {
        self.sensitivity = sens;
    }

    pub fn set_invert_y(&mut self, invert: bool) {
        self.invert_y = invert;
    }

    /// Map raw mouse delta to game-appropriate movement
    pub fn map_mouse_delta(&self, delta: Vec2) -> Vec2 {
        let mut mapped = delta * self.sensitivity;
        
        if self.invert_y {
            mapped.y = -mapped.y;
        }
        
        match self.current_context {
            InputContext::OnFoot => {
                // Standard FPS mouse look
                mapped
            }
            InputContext::Driving => {
                // Driving: reduced sensitivity, different curve
                mapped * 0.5
            }
            InputContext::Boat => {
                // Boat: very reduced sensitivity
                mapped * 0.3
            }
            InputContext::Aircraft => {
                // Aircraft: inverted Y for pitch, high sensitivity
                mapped.y = -mapped.y;
                mapped * 1.5
            }
            InputContext::Menu => {
                // Menu: UI navigation, no camera movement
                Vec2::ZERO
            }
            InputContext::Map => {
                // Map: pan/zoom
                mapped * 2.0
            }
        }
    }

    /// Map keyboard keys based on context (e.g., Space = Jump on foot, Handbrake driving)
    pub fn map_key(&self, key: KeyCode) -> Vec<KeyCode> {
        match self.current_context {
            InputContext::OnFoot => {
                match key {
                    KeyCode::Space => vec![KeyCode::Space], // Jump
                    KeyCode::Shift => vec![KeyCode::Shift], // Sprint
                    KeyCode::Ctrl => vec![KeyCode::Ctrl],   // Crouch
                    _ => vec![key],
                }
            }
            InputContext::Driving => {
                match key {
                    KeyCode::Space => vec![KeyCode::Space], // Handbrake
                    KeyCode::Shift => vec![KeyCode::Shift], // Boost/Nitro
                    KeyCode::Ctrl => vec![KeyCode::Ctrl],   // Look back
                    _ => vec![key],
                }
            }
            InputContext::Boat => {
                match key {
                    KeyCode::Space => vec![KeyCode::Space], // Boost
                    _ => vec![key],
                }
            }
            InputContext::Aircraft => {
                match key {
                    KeyCode::Space => vec![KeyCode::Space], // Afterburner
                    KeyCode::Shift => vec![KeyCode::Shift], // Throttle up
                    KeyCode::Ctrl => vec![KeyCode::Ctrl],   // Throttle down
                    _ => vec![key],
                }
            }
            InputContext::Menu | InputContext::Map => vec![key],
        }
    }

    /// Get context-specific action name for a key
    pub fn get_action_name(&self, key: KeyCode) -> String {
        match self.current_context {
            InputContext::OnFoot => self.on_foot_action(key),
            InputContext::Driving => self.driving_action(key),
            InputContext::Boat => self.boat_action(key),
            InputContext::Aircraft => self.aircraft_action(key),
            InputContext::Menu => self.menu_action(key),
            InputContext::Map => self.map_action(key),
        }
    }

    fn on_foot_action(&self, key: KeyCode) -> String {
        match key {
            KeyCode::W => "Move Forward".into(),
            KeyCode::S => "Move Back".into(),
            KeyCode::A => "Move Left".into(),
            KeyCode::D => "Move Right".into(),
            KeyCode::Space => "Jump".into(),
            KeyCode::Shift => "Sprint".into(),
            KeyCode::Ctrl => "Crouch".into(),
            KeyCode::R => "Reload".into(),
            KeyCode::Q => "Cover".into(),
            KeyCode::MouseRight => "Aim".into(),
            KeyCode::MouseLeft => "Fire".into(),
            KeyCode::Tab => "Weapon Wheel".into(),
            KeyCode::F => "Melee".into(),
            KeyCode::E => "Interact".into(),
            KeyCode::F7 => "Toggle First Person".into(),
            KeyCode::F6 => "Toggle Cursor".into(),
            KeyCode::F9 => "Performance HUD".into(),
            KeyCode::F10 => "Settings".into(),
            _ => format!("{:?}", key),
        }
    }

    fn driving_action(&self, key: KeyCode) -> String {
        match key {
            KeyCode::W => "Accelerate".into(),
            KeyCode::S => "Brake/Reverse".into(),
            KeyCode::A => "Steer Left".into(),
            KeyCode::D => "Steer Right".into(),
            KeyCode::Space => "Handbrake".into(),
            KeyCode::Shift => "Boost/Nitro".into(),
            KeyCode::Ctrl => "Look Back".into(),
            KeyCode::E => "Horn".into(),
            KeyCode::MouseRight => "Camera".into(),
            KeyCode::MouseLeft => "Drive-by Aim".into(),
            KeyCode::F8 => "Camera Auto-center".into(),
            _ => format!("{:?}", key),
        }
    }

    fn boat_action(&self, key: KeyCode) -> String {
        match key {
            KeyCode::W => "Throttle Up".into(),
            KeyCode::S => "Throttle Down".into(),
            KeyCode::A => "Turn Left".into(),
            KeyCode::D => "Turn Right".into(),
            KeyCode::Space => "Boost".into(),
            KeyCode::MouseRight => "Camera".into(),
            _ => format!("{:?}", key),
        }
    }

    fn aircraft_action(&self, key: KeyCode) -> String {
        match key {
            KeyCode::W => "Pitch Down".into(),
            KeyCode::S => "Pitch Up".into(),
            KeyCode::A => "Roll Left".into(),
            KeyCode::D => "Roll Right".into(),
            KeyCode::Q => "Yaw Left".into(),
            KeyCode::E => "Yaw Right".into(),
            KeyCode::Shift => "Throttle Up".into(),
            KeyCode::Ctrl => "Throttle Down".into(),
            KeyCode::Space => "Afterburner".into(),
            KeyCode::MouseRight => "Camera".into(),
            _ => format!("{:?}", key),
        }
    }

    fn menu_action(&self, key: KeyCode) -> String {
        match key {
            KeyCode::Up => "Navigate Up".into(),
            KeyCode::Down => "Navigate Down".into(),
            KeyCode::Left => "Navigate Left".into(),
            KeyCode::Right => "Navigate Right".into(),
            KeyCode::Enter => "Select".into(),
            KeyCode::Escape => "Back/Cancel".into(),
            KeyCode::Tab => "Next Tab".into(),
            KeyCode::F10 => "Settings".into(),
            _ => format!("{:?}", key),
        }
    }

    fn map_action(&self, key: KeyCode) -> String {
        match key {
            KeyCode::MouseLeft => "Pan Map".into(),
            KeyCode::MouseWheelUp => "Zoom In".into(),
            KeyCode::MouseWheelDown => "Zoom Out".into(),
            KeyCode::W => "Pan Up".into(),
            KeyCode::S => "Pan Down".into(),
            KeyCode::A => "Pan Left".into(),
            KeyCode::D => "Pan Right".into(),
            KeyCode::F7 => "Toggle Map Mode".into(),
            _ => format!("{:?}", key),
        }
    }
}