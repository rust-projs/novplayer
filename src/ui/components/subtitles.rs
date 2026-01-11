//! Subtitles UI Component

// This module's functionality is currently implemented directly in app.rs

use iced::Element;

/// Create the subtitles settings panel
pub fn subtitles_panel<'a, Message: 'a>() -> Element<'a, Message> 
where
    Message: Clone,
{
    iced::widget::Space::new(0, 0).into()
}

/// Subtitle display settings
#[derive(Debug, Clone)]
pub struct SubtitleSettings {
    /// Font size (in points)
    pub font_size: u32,
    /// Font color
    pub color: [u8; 3],
    /// Background opacity (0-255)
    pub background_opacity: u8,
    /// Vertical position (0.0 = bottom, 1.0 = top)
    pub vertical_position: f32,
    /// Delay in seconds (positive = delay, negative = advance)
    pub delay: f64,
}

impl Default for SubtitleSettings {
    fn default() -> Self {
        Self {
            font_size: 42,
            color: [255, 255, 255],
            background_opacity: 0,
            vertical_position: 0.05,
            delay: 0.0,
        }
    }
}
