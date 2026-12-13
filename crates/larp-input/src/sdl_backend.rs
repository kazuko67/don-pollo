//! SDL3 Backend for generic controllers (Switch Pro, 8BitDo, etc.)

#[cfg(feature = "sdl3")]
use sdl3::sys::*;
use anyhow::Result;
use std::collections::HashMap;
use crate::{InputState, KeyCode, GamepadState};

/// SDL3 Gamepad Manager
pub struct SdlManager {
    #[cfg(feature = "sdl3")]
    gamepads: HashMap<u32, *mut SDL_Gamepad>,
    initialized: bool,
}

impl SdlManager {
    pub fn new() -> Result<Self> {
        #[cfg(feature = "sdl3")]
        {
            unsafe {
                if SDL_Init(SDL_INIT_GAMEPAD) < 0 {
                    return Err(anyhow::anyhow!("SDL_Init failed: {}", std::ffi::CStr::from_ptr(SDL_GetError()).to_string_lossy()));
                }
                
                // Add gamepad mappings
                SDL_AddGamepadMappingsFromFile(c"gamepad_mappings.txt".as_ptr());
            }
        }
        
        Ok(Self {
            #[cfg(feature = "sdl3")]
            gamepads: HashMap::new(),
            initialized: true,
        })
    }

    pub fn update(&self, input_state: &mut InputState) -> Result<()> {
        #[cfg(feature = "sdl3")]
        {
            // Update gamepad list
            unsafe {
                SDL_UpdateGamepads();
            }
            
            // Check for new gamepads
            for i in 0..unsafe { SDL_GetNumGamepads() } {
                if !self.gamepads.contains_key(&i) {
                    let gamepad = unsafe { SDL_OpenGamepad(i) };
                    if !gamepad.is_null() {
                        self.gamepads.insert(i, gamepad);
                    }
                }
            }
            
            // Update each gamepad
            for (idx, gamepad) in &self.gamepads {
                let joystick = unsafe { SDL_GetGamepadJoystick(*gamepad) };
                if joystick.is_null() { continue; }
                
                let instance_id = unsafe { SDL_GetJoystickInstanceID(joystick) };
                
                let gamepad_state = input_state.gamepad.get_or_insert_with(|| GamepadState {
                    connected: true,
                    buttons: std::collections::HashSet::new(),
                    left_stick: glam::Vec2::ZERO,
                    right_stick: glam::Vec2::ZERO,
                    left_trigger: 0.0,
                    right_trigger: 0.0,
                });
                
                gamepad_state.connected = true;
                
                // Read buttons
                let num_buttons = unsafe { SDL_GetGamepadNumButtons(*gamepad) };
                for btn in 0..num_buttons {
                    let pressed = unsafe { SDL_GetGamepadButton(*gamepad, btn) };
                    let key = self.sdl_button_to_keycode(btn);
                    if pressed {
                        gamepad_state.buttons.insert(key);
                    } else {
                        gamepad_state.buttons.remove(&key);
                    }
                }
                
                // Read axes
                let num_axes = unsafe { SDL_GetGamepadNumAxes(*gamepad) };
                for axis in 0..num_axes {
                    let value = unsafe { SDL_GetGamepadAxis(*gamepad, axis) };
                    let normalized = value as f32 / 32767.0;
                    
                    match axis {
                        0 => gamepad_state.left_stick.x = normalized,      // Left X
                        1 => gamepad_state.left_stick.y = -normalized,     // Left Y
                        2 => gamepad_state.right_stick.x = normalized,     // Right X
                        3 => gamepad_state.right_stick.y = -normalized,    // Right Y
                        4 => gamepad_state.left_trigger = (normalized + 1.0) / 2.0,  // Left Trigger
                        5 => gamepad_state.right_trigger = (normalized + 1.0) / 2.0, // Right Trigger
                        _ => {}
                    }
                }
                
                // Apply deadzone
                let deadzone = 0.15;
                if gamepad_state.left_stick.length() < deadzone { gamepad_state.left_stick = glam::Vec2::ZERO; }
                if gamepad_state.right_stick.length() < deadzone { gamepad_state.right_stick = glam::Vec2::ZERO; }
            }
        }
        
        Ok(())
    }

    #[cfg(feature = "sdl3")]
    fn sdl_button_to_keycode(&self, button: u32) -> KeyCode {
        // SDL gamepad button mapping
        match button {
            0 => KeyCode::PadA,      // South
            1 => KeyCode::PadB,      // East
            2 => KeyCode::PadX,      // West
            3 => KeyCode::PadY,      // North
            4 => KeyCode::PadLB,     // Left Shoulder
            5 => KeyCode::PadRB,     // Right Shoulder
            6 => KeyCode::PadLT,     // Left Trigger
            7 => KeyCode::PadRT,     // Right Trigger
            8 => KeyCode::PadBack,   // Back/Select
            9 => KeyCode::PadStart,  // Start
            10 => KeyCode::PadLS,    // Left Stick
            11 => KeyCode::PadRS,    // Right Stick
            12 => KeyCode::PadUp,    // DPad Up
            13 => KeyCode::PadDown,  // DPad Down
            14 => KeyCode::PadLeft,  // DPad Left
            15 => KeyCode::PadRight, // DPad Right
            _ => KeyCode::PadA,
        }
    }
}

impl Drop for SdlManager {
    fn drop(&mut self) {
        #[cfg(feature = "sdl3")]
        {
            for (_, gamepad) in self.gamepads.drain() {
                unsafe { SDL_CloseGamepad(gamepad); }
            }
            unsafe { SDL_QuitSubSystem(SDL_INIT_GAMEPAD); }
        }
    }
}