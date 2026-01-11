//! Equalizer UI Component

// This module's functionality is currently implemented directly in app.rs

use iced::Element;

/// Create the equalizer panel element
pub fn equalizer_panel<'a, Message: 'a>() -> Element<'a, Message> 
where
    Message: Clone,
{
    iced::widget::Space::new(0, 0).into()
}
