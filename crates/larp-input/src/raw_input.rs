//! Raw Input mouse/keyboard (1:1 camera, direct capture)

use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::Devices::HumanInterfaceDevice::{
    HID_USAGE_GENERIC_KEYBOARD, HID_USAGE_GENERIC_MOUSE, HID_USAGE_PAGE_GENERIC,
};
use anyhow::Result;
use std::sync::Arc;
use parking_lot::Mutex;
use crate::InputState;

pub struct RawInputManager {
    hwnd: HWND,
    mouse_delta: Mutex<glam::Vec2>,
    mouse_wheel: Mutex<f32>,
    keys_down: Mutex<std::collections::HashSet<crate::KeyCode>>,
}

impl RawInputManager {
    pub fn new() -> Result<Self> {
        // Register for raw input
        let devices = [
            RAWINPUTDEVICE {
                usUsagePage: HID_USAGE_PAGE_GENERIC,
                usUsage: HID_USAGE_GENERIC_MOUSE as u16,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: HWND::default(),
            },
            RAWINPUTDEVICE {
                usUsagePage: HID_USAGE_PAGE_GENERIC,
                usUsage: HID_USAGE_GENERIC_KEYBOARD as u16,
                dwFlags: RAWINPUTDEVICE_FLAGS(RIDEV_INPUTSINK.0 | RIDEV_NOHOTKEYS.0),
                hwndTarget: HWND::default(),
            },
        ];
        
        unsafe { RegisterRawInputDevices(&devices, std::mem::size_of::<RAWINPUTDEVICE>() as u32)?; }
        
        Ok(Self {
            hwnd: HWND::default(),
            mouse_delta: Mutex::new(glam::Vec2::ZERO),
            mouse_wheel: Mutex::new(0.0),
            keys_down: Mutex::new(std::collections::HashSet::new()),
        })
    }

    pub fn set_window_handle(&mut self, hwnd: HWND) {
        self.hwnd = hwnd;
        // Re-register with correct hwnd
        let devices = [
            RAWINPUTDEVICE {
                usUsagePage: HID_USAGE_PAGE_GENERIC,
                usUsage: HID_USAGE_GENERIC_MOUSE as u16,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd,
            },
            RAWINPUTDEVICE {
                usUsagePage: HID_USAGE_PAGE_GENERIC,
                usUsage: HID_USAGE_GENERIC_KEYBOARD as u16,
                dwFlags: RAWINPUTDEVICE_FLAGS(RIDEV_INPUTSINK.0 | RIDEV_NOHOTKEYS.0),
                hwndTarget: hwnd,
            },
        ];
        unsafe { RegisterRawInputDevices(&devices, std::mem::size_of::<RAWINPUTDEVICE>() as u32).ok(); }
    }

    pub fn handle_raw_input(&self, lparam: LPARAM) -> Result<()> {
        let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
        let hraw = HRAWINPUT(lparam.0 as *mut _);
        let mut size: u32 = 0;
        let probe = unsafe { GetRawInputData(hraw, RID_INPUT, None, &mut size, header_size) };
        if probe == u32::MAX || size == 0 {
            anyhow::bail!("GetRawInputData(size) failed");
        }
        
        let mut buffer = vec![0u8; size as usize];
        let written = unsafe {
            GetRawInputData(
                hraw,
                RID_INPUT,
                Some(buffer.as_mut_ptr() as *mut _),
                &mut size,
                header_size,
            )
        };
        if written == u32::MAX || written == 0 {
            anyhow::bail!("GetRawInputData(data) failed");
        }
        
        let raw = unsafe { &*(buffer.as_ptr() as *const RAWINPUT) };
        
        if raw.header.dwType == RIM_TYPEMOUSE.0 {
            let mouse = unsafe { raw.data.mouse };
            let mut delta = self.mouse_delta.lock();
            delta.x += mouse.lLastX as f32;
            delta.y += mouse.lLastY as f32;
            drop(delta);
            
            // Button flags and wheel data live in the anonymous union.
            let (button_flags, button_data) = unsafe {
                (mouse.Anonymous.Anonymous.usButtonFlags, mouse.Anonymous.Anonymous.usButtonData)
            };
            if button_flags & (RI_MOUSE_WHEEL as u16) != 0 {
                let mut wheel = self.mouse_wheel.lock();
                *wheel += (button_data as i16) as f32 / 120.0;
            }
            
            // Handle button flags
            // ... button handling
        } else if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
            let kb = unsafe { raw.data.keyboard };
            let vk = kb.VKey;
            let key = self.vk_to_keycode(vk);
            if let Some(k) = key {
                let mut keys = self.keys_down.lock();
                if kb.Flags & (RI_KEY_BREAK as u16) != 0 {
                    keys.remove(&k);
                } else {
                    keys.insert(k);
                }
            }
        }
        Ok(())
    }

    pub fn update(&self, state: &mut InputState) -> Result<()> {
        state.mouse_delta = *self.mouse_delta.lock();
        *self.mouse_delta.lock() = glam::Vec2::ZERO;
        
        state.mouse_wheel = *self.mouse_wheel.lock();
        *self.mouse_wheel.lock() = 0.0;
        
        state.keys = self.keys_down.lock().clone();
        Ok(())
    }

    fn vk_to_keycode(&self, vk: u16) -> Option<crate::KeyCode> {
        use crate::KeyCode::*;
        Some(match vk {
            0x41 => A, 0x42 => B, 0x43 => C, 0x44 => D, 0x45 => E, 0x46 => F,
            0x47 => G, 0x48 => H, 0x49 => I, 0x4A => J, 0x4B => K, 0x4C => L,
            0x4D => M, 0x4E => N, 0x4F => O, 0x50 => P, 0x51 => Q, 0x52 => R,
            0x53 => S, 0x54 => T, 0x55 => U, 0x56 => V, 0x57 => W, 0x58 => X,
            0x59 => Y, 0x5A => Z,
            0x30 => D0, 0x31 => D1, 0x32 => D2, 0x33 => D3, 0x34 => D4,
            0x35 => D5, 0x36 => D6, 0x37 => D7, 0x38 => D8, 0x39 => D9,
            0x70 => F1, 0x71 => F2, 0x72 => F3, 0x73 => F4, 0x74 => F5,
            0x75 => F6, 0x76 => F7, 0x77 => F8, 0x78 => F9, 0x79 => F10,
            0x7A => F11, 0x7B => F12,
            0x1B => Escape, 0x09 => Tab, 0x20 => Space, 0x10 => Shift,
            0x11 => Ctrl, 0x12 => Alt, 0x14 => CapsLock,
            0x25 => Left, 0x27 => Right, 0x26 => Up, 0x28 => Down,
            0x0D => Enter, 0x08 => Backspace, 0x2E => Delete, 0x2D => Insert,
            0x24 => Home, 0x23 => End, 0x21 => PageUp, 0x22 => PageDown,
            0xDB => Oem4, 0xDD => Oem6,
            _ => return None,
        })
    }
}