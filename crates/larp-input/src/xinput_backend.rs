//! XInput Backend for Xbox-compatible controllers

use anyhow::Result;
use windows::Win32::UI::Input::XboxController::*;
use std::sync::Mutex;
use crate::{InputState, KeyCode, GamepadState};

/// XInput Manager
pub struct XInputManager {
    connected: Mutex<[bool; 4]>,
    last_state: Mutex<[XINPUT_STATE; 4]>,
}

impl XInputManager {
    pub fn new() -> Result<Self> {
        Ok(Self {
            connected: Mutex::new([false; 4]),
            last_state: Mutex::new([XINPUT_STATE::default(); 4]),
        })
    }

    pub fn update(&self, input_state: &mut InputState) -> Result<()> {
        let mut connected = self.connected.lock().unwrap();
        let mut last_state = self.last_state.lock().unwrap();
        
        for i in 0..4usize {
            let mut state: XINPUT_STATE = XINPUT_STATE::default();
            let result = unsafe { XInputGetState(i as u32, &mut state) };
            
            if result == 0 { // ERROR_SUCCESS
                connected[i] = true;
                
                // Check for state changes
                let prev = last_state[i];
                last_state[i] = state;
                
                let gamepad = input_state.gamepad.get_or_insert_with(|| GamepadState {
                    connected: true,
                    buttons: std::collections::HashSet::new(),
                    left_stick: glam::Vec2::ZERO,
                    right_stick: glam::Vec2::ZERO,
                    left_trigger: 0.0,
                    right_trigger: 0.0,
                });
                
                gamepad.connected = true;
                
                // Buttons
                let buttons = state.Gamepad.wButtons.0;
                self.update_buttons(&mut gamepad.buttons, buttons, prev.Gamepad.wButtons.0);
                
                // Triggers
                gamepad.left_trigger = state.Gamepad.bLeftTrigger as f32 / 255.0;
                gamepad.right_trigger = state.Gamepad.bRightTrigger as f32 / 255.0;
                
                // Sticks
                gamepad.left_stick = glam::Vec2::new(
                    state.Gamepad.sThumbLX as f32 / 32767.0,
                    -state.Gamepad.sThumbLY as f32 / 32767.0,
                );
                gamepad.right_stick = glam::Vec2::new(
                    state.Gamepad.sThumbRX as f32 / 32767.0,
                    -state.Gamepad.sThumbRY as f32 / 32767.0,
                );
                
                // Apply deadzone
                let deadzone = 0.15;
                if gamepad.left_stick.length() < deadzone { gamepad.left_stick = glam::Vec2::ZERO; }
                if gamepad.right_stick.length() < deadzone { gamepad.right_stick = glam::Vec2::ZERO; }
            } else {
                connected[i] = false;
                if input_state.gamepad.as_ref().map_or(false, |g| g.connected) {
                    // Controller disconnected
                    input_state.gamepad = None;
                }
            }
        }
        
        Ok(())
    }

    fn update_buttons(
        &self,
        current: &mut std::collections::HashSet<KeyCode>,
        buttons: u16,
        prev_buttons: u16,
    ) {
        let button_map = [
            (XINPUT_GAMEPAD_A, KeyCode::PadA),
            (XINPUT_GAMEPAD_B, KeyCode::PadB),
            (XINPUT_GAMEPAD_X, KeyCode::PadX),
            (XINPUT_GAMEPAD_Y, KeyCode::PadY),
            (XINPUT_GAMEPAD_DPAD_UP, KeyCode::PadUp),
            (XINPUT_GAMEPAD_DPAD_DOWN, KeyCode::PadDown),
            (XINPUT_GAMEPAD_DPAD_LEFT, KeyCode::PadLeft),
            (XINPUT_GAMEPAD_DPAD_RIGHT, KeyCode::PadRight),
            (XINPUT_GAMEPAD_LEFT_SHOULDER, KeyCode::PadLB),
            (XINPUT_GAMEPAD_RIGHT_SHOULDER, KeyCode::PadRB),
            (XINPUT_GAMEPAD_LEFT_THUMB, KeyCode::PadLS),
            (XINPUT_GAMEPAD_RIGHT_THUMB, KeyCode::PadRS),
            (XINPUT_GAMEPAD_START, KeyCode::PadStart),
            (XINPUT_GAMEPAD_BACK, KeyCode::PadBack),
        ];
        
        for (mask, key) in button_map {
            let pressed = buttons & mask.0 != 0;
            let was_pressed = prev_buttons & mask.0 != 0;
            
            if pressed {
                current.insert(key);
            } else {
                current.remove(&key);
            }
        }
        
        // Triggers as buttons (with threshold)
        // Note: Triggers are handled as analog in GamepadState
    }

    pub fn set_vibration(&self, user_index: u32, left_motor: u16, right_motor: u16) -> Result<()> {
        let vibration = XINPUT_VIBRATION {
            wLeftMotorSpeed: left_motor,
            wRightMotorSpeed: right_motor,
        };
        let result = unsafe { XInputSetState(user_index, &vibration) };
        if result != 0 {
            Err(anyhow::anyhow!("XInputSetState failed: {}", result))
        } else {
            Ok(())
        }
    }

    pub fn get_capabilities(&self, user_index: u32) -> Result<XINPUT_CAPABILITIES> {
        let mut caps: XINPUT_CAPABILITIES = XINPUT_CAPABILITIES::default();
        let result = unsafe { XInputGetCapabilities(user_index, XINPUT_FLAG_GAMEPAD, &mut caps) };
        if result != 0 {
            Err(anyhow::anyhow!("XInputGetCapabilities failed: {}", result))
        } else {
            Ok(caps)
        }
    }

    pub fn get_battery_info(&self, user_index: u32) -> Result<XINPUT_BATTERY_INFORMATION> {
        let mut info: XINPUT_BATTERY_INFORMATION = XINPUT_BATTERY_INFORMATION::default();
        let result = unsafe { XInputGetBatteryInformation(user_index, BATTERY_DEVTYPE_GAMEPAD, &mut info) };
        if result != 0 {
            Err(anyhow::anyhow!("XInputGetBatteryInformation failed: {}", result))
        } else {
            Ok(info)
        }
    }
}