//! larp-input: Unified input system
//! Raw Input mouse 1:1, context-aware controls, DualSense HID, XInput, SDL3, F10 editor

#![warn(missing_docs)]

pub mod raw_input;
pub mod dualsense;
pub mod xinput_backend;
pub mod sdl_backend;
pub mod keyboard_mouse;
pub mod controls_editor;
pub mod prompts;
pub mod bindings;

use anyhow::Result;
use std::sync::Arc;
use larp_core::CoreConfig;
use parking_lot::RwLock;

/// Input configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InputConfig {
    pub mode: InputMode,
    pub prompts: PromptStyle,
    pub mouse_sensitivity: f32,
    pub mouse_invert_y: bool,
    pub controller_deadzone: f32,
    pub dualsense: DualSenseConfig,
    pub key_bindings: KeyBindings,
    pub enable_sdl3: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum InputMode {
    Auto,
    MnK,
    Pad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PromptStyle {
    Auto,
    PlayStation,
    Keys,
    Xbox,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DualSenseConfig {
    pub enabled: bool,
    pub lightbar: bool,
    pub adaptive_triggers: bool,
    pub rumble: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KeyBindings {
    // On-foot
    pub move_forward: Vec<KeyCode>,
    pub move_back: Vec<KeyCode>,
    pub move_left: Vec<KeyCode>,
    pub move_right: Vec<KeyCode>,
    pub sprint: Vec<KeyCode>,
    pub crouch: Vec<KeyCode>,
    pub jump: Vec<KeyCode>,
    pub reload: Vec<KeyCode>,
    pub cover: Vec<KeyCode>,
    pub aim: Vec<KeyCode>,
    pub fire: Vec<KeyCode>,
    pub alt_fire: Vec<KeyCode>,
    pub weapon_wheel: Vec<KeyCode>,
    pub melee: Vec<KeyCode>,
    pub interact: Vec<KeyCode>,
    
    // Driving
    pub vehicle_accelerate: Vec<KeyCode>,
    pub vehicle_brake: Vec<KeyCode>,
    pub vehicle_steer_left: Vec<KeyCode>,
    pub vehicle_steer_right: Vec<KeyCode>,
    pub vehicle_handbrake: Vec<KeyCode>,
    pub vehicle_horn: Vec<KeyCode>,
    pub vehicle_camera: Vec<KeyCode>,
    pub vehicle_driveby: Vec<KeyCode>,
    
    // Hotkeys
    pub toggle_fov: Vec<KeyCode>,
    pub toggle_cursor: Vec<KeyCode>,
    pub first_person: Vec<KeyCode>,
    pub vehicle_cam_auto: Vec<KeyCode>,
    pub aim_sens_down: Vec<KeyCode>,
    pub aim_sens_up: Vec<KeyCode>,
    pub perf_hud: Vec<KeyCode>,
    pub settings: Vec<KeyCode>,
    pub borderless: Vec<KeyCode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum KeyCode {
    // Keyboard
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    D0, D1, D2, D3, D4, D5, D6, D7, D8, D9,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Escape, Tab, Space, Shift, Ctrl, Alt, CapsLock,
    Left, Right, Up, Down,
    Enter, Backspace, Delete, Insert, Home, End, PageUp, PageDown,
    Oem4, Oem6,
    Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9,
    NumpadAdd, NumpadSub, NumpadMul, NumpadDiv, NumpadEnter, NumpadDecimal,
    // Mouse
    MouseLeft, MouseRight, MouseMiddle, MouseX1, MouseX2, MouseWheelUp, MouseWheelDown,
    // Controller (XInput)
    PadA, PadB, PadX, PadY, PadLB, PadRB, PadLT, PadRT, PadBack, PadStart, PadLS, PadRS,
    PadUp, PadDown, PadLeft, PadRight, PadLX, PadLY, PadRX, PadRY,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            mode: InputMode::Auto,
            prompts: PromptStyle::Auto,
            mouse_sensitivity: 1.0,
            mouse_invert_y: false,
            controller_deadzone: 0.15,
            dualsense: DualSenseConfig {
                enabled: true,
                lightbar: true,
                adaptive_triggers: true,
                rumble: true,
            },
            key_bindings: KeyBindings::default(),
            enable_sdl3: false,
        }
    }
}

impl Default for KeyBindings {
    fn default() -> Self {
        use KeyCode::*;
        Self {
            move_forward: vec![W], move_back: vec![S], move_left: vec![A], move_right: vec![D],
            sprint: vec![Shift], crouch: vec![Ctrl], jump: vec![Space], reload: vec![R],
            cover: vec![Q], aim: vec![MouseRight], fire: vec![MouseLeft], alt_fire: vec![MouseMiddle],
            weapon_wheel: vec![Tab], melee: vec![F], interact: vec![E],
            vehicle_accelerate: vec![W], vehicle_brake: vec![S], vehicle_steer_left: vec![A],
            vehicle_steer_right: vec![D], vehicle_handbrake: vec![Space], vehicle_horn: vec![E],
            vehicle_camera: vec![MouseRight], vehicle_driveby: vec![MouseLeft],
            toggle_fov: vec![F7], toggle_cursor: vec![F6], first_person: vec![F7],
            vehicle_cam_auto: vec![F8], aim_sens_down: vec![Oem4], aim_sens_up: vec![Oem6],
            perf_hud: vec![F9], settings: vec![F10], borderless: vec![Alt, Enter],
        }
    }
}

/// Main input manager
pub struct InputManager {
    config: RwLock<InputConfig>,
    raw_input: raw_input::RawInputManager,
    dualsense: Option<dualsense::DualSenseManager>,
    xinput: xinput_backend::XInputManager,
    sdl: Option<sdl_backend::SdlManager>,
    controls_editor: controls_editor::ControlsEditor,
    current_context: RwLock<InputContext>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputContext {
    OnFoot,
    Driving,
    Boat,
    Aircraft,
    Menu,
    Map,
}

impl InputManager {
    pub fn new(config: &InputConfig, core_config: &CoreConfig) -> Result<Self> {
        let raw_input = raw_input::RawInputManager::new()?;
        let dualsense = if config.dualsense.enabled {
            Some(dualsense::DualSenseManager::new(&config.dualsense)?)
        } else { None };
        let xinput = xinput_backend::XInputManager::new()?;
        let sdl = if config.enable_sdl3 {
            Some(sdl_backend::SdlManager::new()?)
        } else { None };
        let controls_editor = controls_editor::ControlsEditor::new(config.clone());
        
        Ok(Self {
            config: RwLock::new(config.clone()),
            raw_input,
            dualsense,
            xinput,
            sdl,
            controls_editor,
            current_context: RwLock::new(InputContext::OnFoot),
        })
    }

    pub fn update(&mut self) -> Result<InputState> {
        let mut state = InputState::default();
        
        // Update all backends
        self.raw_input.update(&mut state)?;
        self.xinput.update(&mut state)?;
        if let Some(ds) = &mut self.dualsense { ds.update(&mut state)?; }
        if let Some(sdl) = &mut self.sdl { sdl.update(&mut state)?; }
        
        // Apply context-aware remapping
        let ctx = *self.current_context.read();
        self.apply_context_mapping(ctx, &mut state);
        
        // Check for controls editor toggle (F10)
        if state.key_pressed(KeyCode::F10) {
            self.controls_editor.toggle();
        }
        
        if self.controls_editor.is_open() {
            self.controls_editor.update(&mut state)?;
        }
        
        Ok(state)
    }

    fn apply_context_mapping(&self, ctx: InputContext, state: &mut InputState) {
        // Context-aware driving/boat/aircraft controls
        // Surgical RAGE actions: H headlights, G quick throw, X swap shoulder, Ctrl dive, RMB drive-by
        match ctx {
            InputContext::Driving => {
                // Remap for driving
            }
            InputContext::Boat => {
                // Remap for boat
            }
            InputContext::Aircraft => {
                // Remap for aircraft
            }
            _ => {}
        }
    }

    pub fn set_context(&self, ctx: InputContext) {
        *self.current_context.write() = ctx;
    }

    pub fn config(&self) -> &RwLock<InputConfig> { &self.config }
    pub fn controls_editor(&self) -> &controls_editor::ControlsEditor { &self.controls_editor }
}

/// Input state snapshot per frame
#[derive(Debug, Default, Clone)]
pub struct InputState {
    pub keys: std::collections::HashSet<KeyCode>,
    pub mouse_delta: glam::Vec2,
    pub mouse_pos: glam::Vec2,
    pub mouse_wheel: f32,
    pub gamepad: Option<GamepadState>,
    pub touch: Vec<TouchState>,
}

#[derive(Debug, Clone)]
pub struct GamepadState {
    pub connected: bool,
    pub buttons: std::collections::HashSet<KeyCode>,
    pub left_stick: glam::Vec2,
    pub right_stick: glam::Vec2,
    pub left_trigger: f32,
    pub right_trigger: f32,
}

#[derive(Debug, Clone)]
pub struct TouchState {
    pub id: u64,
    pub pos: glam::Vec2,
    pub pressure: f32,
}

impl InputState {
    pub fn key_down(&self, key: KeyCode) -> bool { self.keys.contains(&key) }
    pub fn key_pressed(&self, key: KeyCode) -> bool { self.keys.contains(&key) } // Simplified
    pub fn key_released(&self, key: KeyCode) -> bool { !self.keys.contains(&key) }
}