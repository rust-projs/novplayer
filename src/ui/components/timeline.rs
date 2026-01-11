//! Timeline - Seek bar component

// This module's functionality is currently implemented directly in app.rs

use iced::Element;

/// Create the timeline/seek bar element
pub fn timeline<'a, Message: 'a>() -> Element<'a, Message> 
where
    Message: Clone,
{
    iced::widget::Space::new(0, 0).into()
}
