//! Player module - Media playback engine

mod engine;
mod controls;
mod equalizer;
pub mod decoder;
pub mod audio;

pub use engine::PlayerEngine;
pub use controls::PlaybackControls;
pub use equalizer::EqualizerPreset;

/// Current player state
#[derive(Debug, Clone)]
pub enum PlayerState {
    /// No file loaded
    Stopped,
    /// Currently playing with file title
    Playing(String),
    /// Paused with file title
    Paused(String),
}

impl Default for PlayerState {
    fn default() -> Self {
        Self::Stopped
    }
}
