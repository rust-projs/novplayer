//! NovPlayer - A modern, cross-platform media player
//!
//! Built with Rust, powered by libmpv for playback and iced for the UI.

mod app;
mod player;
mod playlist;
mod ui;
mod utils;

pub use app::NovPlayer;
pub use player::{PlayerEngine, PlayerState, PlaybackControls};
pub use playlist::PlaylistManager;
pub use utils::Config;
