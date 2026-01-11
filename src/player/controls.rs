//! Playback Controls - High-level control interface

use anyhow::Result;

/// Playback control trait
pub trait PlaybackControls {
    /// Start or resume playback
    fn play(&mut self) -> Result<()>;
    
    /// Pause playback
    fn pause(&mut self) -> Result<()>;
    
    /// Stop playback and unload file
    fn stop(&mut self) -> Result<()>;
    
    /// Toggle between play and pause
    fn toggle_play_pause(&mut self) -> Result<()>;
    
    /// Seek to absolute position in seconds
    fn seek_to(&mut self, position: f64) -> Result<()>;
    
    /// Seek relative to current position
    fn seek_relative(&mut self, delta: f64) -> Result<()>;
    
    /// Set volume (0.0 to 1.0)
    fn set_volume(&mut self, volume: f32) -> Result<()>;
    
    /// Get current volume
    fn get_volume(&self) -> Result<f32>;
    
    /// Toggle mute
    fn toggle_mute(&mut self) -> Result<()>;
    
    /// Get current playback position
    fn get_position(&self) -> Result<f64>;
    
    /// Get total duration
    fn get_duration(&self) -> Result<f64>;
    
    /// Check if currently playing
    fn is_playing(&self) -> bool;
}
