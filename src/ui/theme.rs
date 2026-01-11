//! NovPlayer Theme - Modern dark theme inspired by KMPlayer

use iced::{Color, Theme};
use iced::theme::Palette;

/// NovPlayer theme configuration
pub struct NovTheme;

impl NovTheme {
    /// Create the dark theme
    pub fn dark() -> Theme {
        Theme::custom(
            "NovPlayer Dark".to_string(),
            Palette {
                background: Color::from_rgb(0.05, 0.05, 0.05),  // #0D0D0D
                text: Color::from_rgb(0.9, 0.9, 0.9),            // Light text
                primary: Color::from_rgb(0.0, 0.66, 1.0),        // #00A8FF - Blue accent
                success: Color::from_rgb(0.2, 0.8, 0.4),         // Green
                danger: Color::from_rgb(0.9, 0.2, 0.2),          // Red
            },
        )
    }
}

/// Color constants for the theme
pub mod colors {
    use iced::Color;

    /// Background colors
    pub const BACKGROUND_DARK: Color = Color::from_rgb(0.05, 0.05, 0.05);
    pub const BACKGROUND_PANEL: Color = Color::from_rgb(0.1, 0.1, 0.1);
    pub const BACKGROUND_CONTROL: Color = Color::from_rgb(0.15, 0.15, 0.15);
    pub const BACKGROUND_HOVER: Color = Color::from_rgb(0.2, 0.2, 0.2);

    /// Accent colors
    pub const ACCENT_BLUE: Color = Color::from_rgb(0.0, 0.66, 1.0);
    pub const ACCENT_ORANGE: Color = Color::from_rgb(1.0, 0.5, 0.0);
    pub const ACCENT_GREEN: Color = Color::from_rgb(0.2, 0.8, 0.4);
    pub const ACCENT_RED: Color = Color::from_rgb(0.9, 0.2, 0.2);

    /// Text colors
    pub const TEXT_PRIMARY: Color = Color::from_rgb(0.9, 0.9, 0.9);
    pub const TEXT_SECONDARY: Color = Color::from_rgb(0.6, 0.6, 0.6);
    pub const TEXT_MUTED: Color = Color::from_rgb(0.4, 0.4, 0.4);

    /// Seek bar colors
    pub const SEEK_BACKGROUND: Color = Color::from_rgb(0.2, 0.2, 0.2);
    pub const SEEK_PROGRESS: Color = Color::from_rgb(0.0, 0.66, 1.0);
    pub const SEEK_BUFFERED: Color = Color::from_rgb(0.3, 0.3, 0.3);
    pub const SEEK_HANDLE: Color = Color::from_rgb(1.0, 1.0, 1.0);

    /// Glassmorphism effect
    pub const GLASS_BACKGROUND: Color = Color::from_rgba(0.1, 0.1, 0.1, 0.8);
    pub const GLASS_BORDER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.1);
}

/// Icon characters (using Unicode symbols, can be replaced with SVG later)
pub mod icons {
    pub const PLAY: &str = "▶";
    pub const PAUSE: &str = "⏸";
    pub const STOP: &str = "⏹";
    pub const PREVIOUS: &str = "⏮";
    pub const NEXT: &str = "⏭";
    pub const REWIND: &str = "⏪";
    pub const FORWARD: &str = "⏩";
    pub const VOLUME_HIGH: &str = "🔊";
    pub const VOLUME_MEDIUM: &str = "🔉";
    pub const VOLUME_LOW: &str = "🔈";
    pub const VOLUME_MUTE: &str = "🔇";
    pub const FULLSCREEN: &str = "⛶";
    pub const FULLSCREEN_EXIT: &str = "⊡";
    pub const SETTINGS: &str = "⚙";
    pub const PLAYLIST: &str = "☰";
    pub const SUBTITLES: &str = "CC";
    pub const EQUALIZER: &str = "♫";
    pub const FOLDER: &str = "📁";
    pub const FILE: &str = "📄";
    pub const CLOSE: &str = "✕";
    pub const CHECK: &str = "✓";
    pub const SHUFFLE: &str = "🔀";
    pub const REPEAT: &str = "🔁";
    pub const REPEAT_ONE: &str = "🔂";
}

/// Spacing constants
pub mod spacing {
    pub const TINY: u16 = 4;
    pub const SMALL: u16 = 8;
    pub const MEDIUM: u16 = 12;
    pub const LARGE: u16 = 16;
    pub const XLARGE: u16 = 24;
    pub const XXLARGE: u16 = 32;
}

/// Font sizes
pub mod font_size {
    pub const TINY: f32 = 10.0;
    pub const SMALL: f32 = 12.0;
    pub const NORMAL: f32 = 14.0;
    pub const MEDIUM: f32 = 16.0;
    pub const LARGE: f32 = 20.0;
    pub const XLARGE: f32 = 24.0;
    pub const TITLE: f32 = 32.0;
    pub const HERO: f32 = 48.0;
}

/// Border radius constants
pub mod radius {
    pub const SMALL: f32 = 4.0;
    pub const MEDIUM: f32 = 8.0;
    pub const LARGE: f32 = 12.0;
    pub const PILL: f32 = 999.0;
}
