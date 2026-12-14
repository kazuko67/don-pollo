//! F10 Live Controls Editor (VODKA/Darner port)

use anyhow::Result;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use crate::{InputConfig, InputState, KeyCode, KeyBindings};

/// Live controls editor state
pub struct ControlsEditor {
    config: Arc<Mutex<InputConfig>>,
    open: Mutex<bool>,
    selected_action: Mutex<Option<String>>,
    waiting_for_key: Mutex<bool>,
    key_map: HashMap<String, Vec<KeyCode>>,
}

impl ControlsEditor {
    pub fn new(config: InputConfig) -> Self {
        let mut key_map = HashMap::new();
        // Build reverse mapping from action name to keys
        let bindings = &config.key_bindings;
        
        macro_rules! add_mapping {
            ($name:expr, $field:ident) => {
                key_map.insert($name.to_string(), bindings.$field.clone());
            };
        }
        
        add_mapping!("Move Forward", move_forward);
        add_mapping!("Move Back", move_back);
        add_mapping!("Move Left", move_left);
        add_mapping!("Move Right", move_right);
        add_mapping!("Sprint", sprint);
        add_mapping!("Crouch", crouch);
        add_mapping!("Jump/Handbrake", jump);
        add_mapping!("Reload", reload);
        add_mapping!("Cover", cover);
        add_mapping!("Aim", aim);
        add_mapping!("Fire", fire);
        add_mapping!("Alt Fire", alt_fire);
        add_mapping!("Weapon Wheel", weapon_wheel);
        add_mapping!("Melee", melee);
        add_mapping!("Interact", interact);
        add_mapping!("Vehicle Accelerate", vehicle_accelerate);
        add_mapping!("Vehicle Brake", vehicle_brake);
        add_mapping!("Vehicle Steer Left", vehicle_steer_left);
        add_mapping!("Vehicle Steer Right", vehicle_steer_right);
        add_mapping!("Vehicle Handbrake", vehicle_handbrake);
        add_mapping!("Vehicle Horn", vehicle_horn);
        add_mapping!("Vehicle Camera", vehicle_camera);
        add_mapping!("Vehicle Drive-by", vehicle_driveby);
        add_mapping!("Toggle FOV", toggle_fov);
        add_mapping!("Toggle Cursor", toggle_cursor);
        add_mapping!("First Person", first_person);
        add_mapping!("Vehicle Cam Auto", vehicle_cam_auto);
        add_mapping!("Aim Sens Down", aim_sens_down);
        add_mapping!("Aim Sens Up", aim_sens_up);
        add_mapping!("Perf HUD", perf_hud);
        add_mapping!("Settings", settings);
        add_mapping!("Borderless", borderless);
        
        Self {
            config: Arc::new(Mutex::new(config)),
            open: Mutex::new(false),
            selected_action: Mutex::new(None),
            waiting_for_key: Mutex::new(false),
            key_map,
        }
    }

    pub fn is_open(&self) -> bool {
        *self.open.lock().unwrap()
    }

    pub fn toggle(&self) {
        let mut open = self.open.lock().unwrap();
        *open = !*open;
        if *open {
            tracing::info!("Controls editor opened");
        } else {
            tracing::info!("Controls editor closed");
        }
    }

    pub fn update(&self, input_state: &mut InputState) -> Result<()> {
        if !self.is_open() { return Ok(()); }
        
        // Handle key binding capture
        if *self.waiting_for_key.lock().unwrap() {
            for key in &input_state.keys {
                if let Some(action) = self.selected_action.lock().unwrap().clone() {
                    self.bind_key(&action, *key)?;
                }
            }
            *self.waiting_for_key.lock().unwrap() = false;
        }
        
        Ok(())
    }

    pub fn bind_key(&self, action: &str, key: KeyCode) -> Result<()> {
        let mut config = self.config.lock().unwrap();
        
        macro_rules! set_binding {
            ($field:ident) => {
                if stringify!($field).replace('_', " ") == action {
                    config.key_bindings.$field = vec![key];
                    return Ok(());
                }
            };
        }
        
        set_binding!(move_forward);
        set_binding!(move_back);
        set_binding!(move_left);
        set_binding!(move_right);
        set_binding!(sprint);
        set_binding!(crouch);
        set_binding!(jump);
        set_binding!(reload);
        set_binding!(cover);
        set_binding!(aim);
        set_binding!(fire);
        set_binding!(alt_fire);
        set_binding!(weapon_wheel);
        set_binding!(melee);
        set_binding!(interact);
        set_binding!(vehicle_accelerate);
        set_binding!(vehicle_brake);
        set_binding!(vehicle_steer_left);
        set_binding!(vehicle_steer_right);
        set_binding!(vehicle_handbrake);
        set_binding!(vehicle_horn);
        set_binding!(vehicle_camera);
        set_binding!(vehicle_driveby);
        set_binding!(toggle_fov);
        set_binding!(toggle_cursor);
        set_binding!(first_person);
        set_binding!(vehicle_cam_auto);
        set_binding!(aim_sens_down);
        set_binding!(aim_sens_up);
        set_binding!(perf_hud);
        set_binding!(settings);
        set_binding!(borderless);
        
        Err(anyhow::anyhow!("Unknown action: {}", action))
    }

    pub fn start_binding(&self, action: String) {
        *self.selected_action.lock().unwrap() = Some(action);
        *self.waiting_for_key.lock().unwrap() = true;
    }

    pub fn get_bindings(&self) -> HashMap<String, Vec<KeyCode>> {
        self.key_map.clone()
    }

    pub fn reset_to_defaults(&self) {
        let mut config = self.config.lock().unwrap();
        config.key_bindings = KeyBindings::default();
        tracing::info!("Key bindings reset to defaults");
    }
}