//! Video View - Main video display widget

use iced::widget::container;
use iced::{Color, Element, Length, Theme};

/// Video view component
/// 
/// Note: In a full implementation, this would integrate with libmpv's
/// OpenGL rendering callback to display video frames directly.
/// For now, this is a placeholder that will be enhanced with proper
/// video rendering integration.
pub fn video_view<'a, Message: 'a>() -> Element<'a, Message> {
    container(
        iced::widget::text("")
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_theme: &Theme| container::Style {
        background: Some(Color::BLACK.into()),
        ..Default::default()
    })
    .into()
}

/// Aspect ratio options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AspectRatio {
    /// Use video's native aspect ratio
    #[default]
    Auto,
    /// 16:9 widescreen
    Widescreen,
    /// 4:3 standard
    Standard,
    /// 21:9 ultrawide
    Ultrawide,
    /// Stretch to fill
    Stretch,
}

impl AspectRatio {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Widescreen => "16:9",
            Self::Standard => "4:3",
            Self::Ultrawide => "21:9",
            Self::Stretch => "Stretch",
        }
    }

    pub fn ratio(&self) -> Option<f32> {
        match self {
            Self::Auto => None,
            Self::Widescreen => Some(16.0 / 9.0),
            Self::Standard => Some(4.0 / 3.0),
            Self::Ultrawide => Some(21.0 / 9.0),
            Self::Stretch => None,
        }
    }
}
