//! Resolution Management for Ultrawide

use anyhow::Result;

/// Supported ultrawide resolutions
pub fn get_ultrawide_resolutions() -> Vec<(u32, u32)> {
    vec![
        // 21:9
        (3440, 1440),
        (2560, 1080),
        (5120, 2160),
        // 32:9
        (5120, 1440),
        (3840, 1080),
        // 48:9 (super ultrawide)
        (7680, 1440),
        // 16:10
        (3840, 2400),
        (2560, 1600),
        (1920, 1200),
        (1680, 1050),
        (1280, 800),
    ]
}

pub fn get_aspect_ratio(width: u32, height: u32) -> f32 {
    width as f32 / height as f32
}

pub fn is_ultrawide(width: u32, height: u32) -> bool {
    let aspect = get_aspect_ratio(width, height);
    aspect > 1.85 // Wider than 16:9 (1.77)
}