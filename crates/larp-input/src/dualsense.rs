//! DualSense / DualShock 4 HID Implementation (Darner port)

use anyhow::Result;
use hidapi::HidApi;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use crate::{InputState, KeyCode, DualSenseConfig};

/// DualSense HID Manager
pub struct DualSenseManager {
    hid_api: HidApi,
    device: Option<Arc<Mutex<hidapi::HidDevice>>>,
    config: DualSenseConfig,
    state: Arc<Mutex<DualSenseState>>,
    rumble_thread: Option<thread::JoinHandle<()>>,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
}

#[derive(Debug, Default, Clone)]
struct DualSenseState {
    connected: bool,
    buttons: u32,
    left_stick: (i16, i16),
    right_stick: (i16, i16),
    left_trigger: u8,
    right_trigger: u8,
    battery: u8,
    charging: bool,
    touchpad: Option<(u16, u16)>,
    gyro: Option<(i16, i16, i16)>,
    accel: Option<(i16, i16, i16)>,
    weak_magnitude: u8,
    strong_magnitude: u8,
    lightbar_r: u8,
    lightbar_g: u8,
    lightbar_b: u8,
    l2_mode: u8,
    l2_force: u8,
    r2_mode: u8,
    r2_force: u8,
    player_led: u8,
}

/// DualSense HID constants
const VENDOR_ID_SONY: u16 = 0x054C;
const PRODUCT_ID_DUALSENSE: u16 = 0x0CE6;
const PRODUCT_ID_DUALSENSE_EDGE: u16 = 0x0DF2;
const PRODUCT_ID_DUALSHOCK4: u16 = 0x09CC;
const PRODUCT_ID_DUALSHOCK4_V2: u16 = 0x0BA0;

const REPORT_ID_INPUT: u8 = 0x01;
const REPORT_ID_OUTPUT: u8 = 0x02;
const REPORT_ID_FEATURE: u8 = 0x03;

/// Button bitmasks (input report)
const BTN_CROSS: u32 = 1 << 0;
const BTN_CIRCLE: u32 = 1 << 1;
const BTN_SQUARE: u32 = 1 << 2;
const BTN_TRIANGLE: u32 = 1 << 3;
const BTN_L1: u32 = 1 << 4;
const BTN_R1: u32 = 1 << 5;
const BTN_L2: u32 = 1 << 6;
const BTN_R2: u32 = 1 << 7;
const BTN_L3: u32 = 1 << 8;
const BTN_R3: u32 = 1 << 9;
const BTN_OPTIONS: u32 = 1 << 10;
const BTN_CREATE: u32 = 1 << 11; // Share on DS4
const BTN_PS: u32 = 1 << 12;
const BTN_TOUCHPAD: u32 = 1 << 13;
const BTN_MUTE: u32 = 1 << 14; // DualSense only
const BTN_DPAD_UP: u32 = 1 << 16;
const BTN_DPAD_DOWN: u32 = 1 << 17;
const BTN_DPAD_LEFT: u32 = 1 << 18;
const BTN_DPAD_RIGHT: u32 = 1 << 19;

impl DualSenseManager {
    pub fn new(config: &DualSenseConfig) -> Result<Self> {
        let hid_api = HidApi::new()?;
        let shutdown = Arc::new(std::sync::atomic::AtomicBool::new(false));
        
        let manager = Self {
            hid_api,
            device: None,
            config: config.clone(),
            state: Arc::new(Mutex::new(DualSenseState::default())),
            rumble_thread: None,
            shutdown,
        };
        
        Ok(manager)
    }

    /// Connect to first available DualSense/DS4
    pub fn connect(&mut self) -> Result<bool> {
        let mut opened: Option<(hidapi::HidDevice, String)> = None;
        for device_info in self.hid_api.device_list() {
            let is_controller = matches!(
                (device_info.vendor_id(), device_info.product_id()),
                (VENDOR_ID_SONY, PRODUCT_ID_DUALSENSE)
                    | (VENDOR_ID_SONY, PRODUCT_ID_DUALSENSE_EDGE)
                    | (VENDOR_ID_SONY, PRODUCT_ID_DUALSHOCK4)
                    | (VENDOR_ID_SONY, PRODUCT_ID_DUALSHOCK4_V2)
            );
            if is_controller {
                let device = device_info.open_device(&self.hid_api)?;
                // Set non-blocking
                device.set_blocking_mode(false)?;
                opened = Some((device, format!("{:?}", device_info.product_string())));
                break;
            }
        }
        if let Some((device, name)) = opened {
            self.device = Some(Arc::new(Mutex::new(device)));
            self.start_rumble_thread();
            self.state.lock().unwrap().connected = true;
            tracing::info!("DualSense connected: {}", name);
            return Ok(true);
        }
        Ok(false)
    }

    fn start_rumble_thread(&mut self) {
        let device = self.device.clone().unwrap();
        let shutdown = self.shutdown.clone();
        let config = self.config.clone();
        let state = self.state.clone();
        
        let handle = thread::spawn(move || {
            while !shutdown.load(std::sync::atomic::Ordering::Relaxed) {
                // Read input report
                let mut buf = [0u8; 64];
                if let Ok(size) = device.lock().unwrap().read(&mut buf) {
                    if size > 0 {
                        Self::parse_input_report(&buf[..size], &mut state.lock().unwrap());
                    }
                }
                
                // Write output report (rumble, lightbar, triggers) from the
                // shared state so setters take effect on the wire.
                let snapshot = state.lock().unwrap().clone();
                Self::write_output_report(&device, &snapshot, &config);
                
                thread::sleep(Duration::from_millis(4)); // ~250Hz
            }
        });
        
        self.rumble_thread = Some(handle);
    }

    fn parse_input_report(data: &[u8], state: &mut DualSenseState) {
        if data.len() < 64 { return; }
        if data[0] != REPORT_ID_INPUT { return; }
        
        // Parse buttons (bytes 8-11)
        let buttons = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        state.buttons = buttons;
        
        // Parse sticks (bytes 1-4)
        state.left_stick = (data[1] as i16 - 128, data[2] as i16 - 128);
        state.right_stick = (data[3] as i16 - 128, data[4] as i16 - 128);
        
        // Parse triggers (bytes 5-6)
        state.left_trigger = data[5];
        state.right_trigger = data[6];
        
        // Battery (byte 54)
        state.battery = data[54] & 0x0F;
        state.charging = (data[54] & 0x10) != 0;
    }

    fn write_output_report(device: &Arc<Mutex<hidapi::HidDevice>>, state: &DualSenseState, config: &DualSenseConfig) {
        let mut buf = [0u8; 48];
        buf[0] = REPORT_ID_OUTPUT;
        
        // Rumble (bytes 1-4)
        buf[1] = state.weak_magnitude;   // Left (weak) motor
        buf[2] = state.strong_magnitude; // Right (strong) motor
        buf[3] = 0; // Reserved
        buf[4] = 0; // Reserved
        
        // Lightbar (bytes 5-7) - DualSense only
        if config.lightbar {
            buf[5] = state.lightbar_r;
            buf[6] = state.lightbar_g;
            buf[7] = state.lightbar_b;
        }
        
        // Adaptive triggers (bytes 8-15) - DualSense only
        if config.adaptive_triggers {
            buf[8] = state.l2_mode;      // L2 mode
            buf[9] = state.l2_force;     // L2 force
            buf[10] = state.r2_mode;     // R2 mode
            buf[11] = state.r2_force;    // R2 force
            // ... more trigger params
        }
        
        // Player LED (byte 38)
        buf[38] = state.player_led;
        
        let _ = device.lock().unwrap().write(&buf);
    }

    pub fn update(&self, input_state: &mut InputState) -> Result<()> {
        let state = self.state.lock().unwrap();
        
        if !state.connected { return Ok(()); }
        
        // Map buttons to KeyCode
        if state.buttons & BTN_CROSS != 0 { input_state.keys.insert(KeyCode::PadA); }
        if state.buttons & BTN_CIRCLE != 0 { input_state.keys.insert(KeyCode::PadB); }
        if state.buttons & BTN_SQUARE != 0 { input_state.keys.insert(KeyCode::PadX); }
        if state.buttons & BTN_TRIANGLE != 0 { input_state.keys.insert(KeyCode::PadY); }
        if state.buttons & BTN_L1 != 0 { input_state.keys.insert(KeyCode::PadLB); }
        if state.buttons & BTN_R1 != 0 { input_state.keys.insert(KeyCode::PadRB); }
        if state.buttons & BTN_L2 != 0 { input_state.keys.insert(KeyCode::PadLT); }
        if state.buttons & BTN_R2 != 0 { input_state.keys.insert(KeyCode::PadRT); }
        if state.buttons & BTN_L3 != 0 { input_state.keys.insert(KeyCode::PadLS); }
        if state.buttons & BTN_R3 != 0 { input_state.keys.insert(KeyCode::PadRS); }
        if state.buttons & BTN_OPTIONS != 0 { input_state.keys.insert(KeyCode::PadStart); }
        if state.buttons & BTN_CREATE != 0 { input_state.keys.insert(KeyCode::PadBack); }
        if state.buttons & BTN_PS != 0 { input_state.keys.insert(KeyCode::PadStart); } // PS button
        if state.buttons & BTN_TOUCHPAD != 0 { input_state.keys.insert(KeyCode::PadLS); } // Touchpad click
        
        // D-pad
        if state.buttons & BTN_DPAD_UP != 0 { input_state.keys.insert(KeyCode::PadUp); }
        if state.buttons & BTN_DPAD_DOWN != 0 { input_state.keys.insert(KeyCode::PadDown); }
        if state.buttons & BTN_DPAD_LEFT != 0 { input_state.keys.insert(KeyCode::PadLeft); }
        if state.buttons & BTN_DPAD_RIGHT != 0 { input_state.keys.insert(KeyCode::PadRight); }
        
        // Sticks (normalized to -1..1)
        let gamepad = input_state.gamepad.get_or_insert_with(|| crate::GamepadState {
            connected: true,
            buttons: std::collections::HashSet::new(),
            left_stick: glam::Vec2::ZERO,
            right_stick: glam::Vec2::ZERO,
            left_trigger: 0.0,
            right_trigger: 0.0,
        });
        
        gamepad.left_stick = glam::Vec2::new(
            state.left_stick.0 as f32 / 127.0,
            -state.left_stick.1 as f32 / 127.0,
        );
        gamepad.right_stick = glam::Vec2::new(
            state.right_stick.0 as f32 / 127.0,
            -state.right_stick.1 as f32 / 127.0,
        );
        gamepad.left_trigger = state.left_trigger as f32 / 255.0;
        gamepad.right_trigger = state.right_trigger as f32 / 255.0;
        
        // Apply deadzone
        let deadzone = 0.15;
        if gamepad.left_stick.length() < deadzone { gamepad.left_stick = glam::Vec2::ZERO; }
        if gamepad.right_stick.length() < deadzone { gamepad.right_stick = glam::Vec2::ZERO; }
        
        Ok(())
    }

    pub fn set_rumble(&self, weak: u8, strong: u8) {
        let mut state = self.state.lock().unwrap();
        state.weak_magnitude = weak;
        state.strong_magnitude = strong;
    }

    pub fn set_lightbar(&self, r: u8, g: u8, b: u8) {
        let mut state = self.state.lock().unwrap();
        state.lightbar_r = r;
        state.lightbar_g = g;
        state.lightbar_b = b;
    }

    pub fn set_adaptive_triggers(&self, l2_mode: u8, l2_force: u8, r2_mode: u8, r2_force: u8) {
        let mut state = self.state.lock().unwrap();
        state.l2_mode = l2_mode;
        state.l2_force = l2_force;
        state.r2_mode = r2_mode;
        state.r2_force = r2_force;
    }

    pub fn is_connected(&self) -> bool {
        self.state.lock().unwrap().connected
    }
}

impl Drop for DualSenseManager {
    fn drop(&mut self) {
        self.shutdown.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(handle) = self.rumble_thread.take() {
            handle.join().ok();
        }
    }
}

