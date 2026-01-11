//! Volume - Volume control component

// This module's functionality is currently implemented directly in app.rs

use iced::Element;

/// Create the volume control element
pub fn volume_control<'a, Message: 'a>() -> Element<'a, Message> 
where
    Message: Clone,
{
    iced::widget::Space::new(0, 0).into()
}
