//! Configuration - User preferences and settings

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::player::EqualizerPreset;

/// User configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Last opened directory
    pub last_directory: Option<PathBuf>,
    
    /// Volume level (0.0 to 1.0)
    pub volume: f32,
    
    /// Mute state
    pub muted: bool,
    
    /// Last used equalizer preset
    pub eq_preset: String,
    
    /// Custom equalizer bands
    pub eq_bands: [f32; 10],
    
    /// Subtitle settings
    pub subtitle_font_size: u32,
    pub subtitle_delay: f64,
    
    /// Playback settings
    pub playback_speed: f64,
    pub hardware_acceleration: bool,
    
    /// Window settings
    pub window_width: u32,
    pub window_height: u32,
    pub fullscreen: bool,
    
    /// Playlist settings
    pub shuffle: bool,
    pub repeat_mode: String,
    
    /// Recent files
    pub recent_files: Vec<PathBuf>,
    pub max_recent_files: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            last_directory: dirs::video_dir(),
            volume: 1.0,
            muted: false,
            eq_preset: "Flat".to_string(),
            eq_bands: [0.0; 10],
            subtitle_font_size: 42,
            subtitle_delay: 0.0,
            playback_speed: 1.0,
            hardware_acceleration: true,
            window_width: 1280,
            window_height: 720,
            fullscreen: false,
            shuffle: false,
            repeat_mode: "Off".to_string(),
            recent_files: Vec::new(),
            max_recent_files: 10,
        }
    }
}

impl Config {
    /// Get the config file path
    fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("novplayer").join("config.json"))
    }

    /// Load configuration from disk
    pub fn load() -> Result<Self> {
        let path = Self::config_path().ok_or_else(|| anyhow::anyhow!("No config directory"))?;
        
        if !path.exists() {
            return Ok(Self::default());
        }

        let content = std::fs::read_to_string(&path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    }

    /// Save configuration to disk
    pub fn save(&self) -> Result<()> {
        let path = Self::config_path().ok_or_else(|| anyhow::anyhow!("No config directory"))?;
        
        // Create directory if it doesn't exist
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    /// Add a file to recent files
    pub fn add_recent_file(&mut self, path: PathBuf) {
        // Remove if already exists
        self.recent_files.retain(|p| p != &path);
        
        // Add to front
        self.recent_files.insert(0, path);
        
        // Truncate to max
        self.recent_files.truncate(self.max_recent_files);
    }

    /// Get equalizer preset enum from string
    pub fn get_eq_preset(&self) -> EqualizerPreset {
        match self.eq_preset.as_str() {
            "Flat" => EqualizerPreset::Flat,
            "Rock" => EqualizerPreset::Rock,
            "Pop" => EqualizerPreset::Pop,
            "Classical" => EqualizerPreset::Classical,
            "BassBoost" => EqualizerPreset::BassBoost,
            "TrebleBoost" => EqualizerPreset::TrebleBoost,
            "Vocal" => EqualizerPreset::Vocal,
            _ => EqualizerPreset::Custom,
        }
    }

    /// Set equalizer preset from enum
    pub fn set_eq_preset(&mut self, preset: EqualizerPreset) {
        self.eq_preset = format!("{:?}", preset);
        if preset != EqualizerPreset::Custom {
            self.eq_bands = preset.get_bands();
        }
    }
}
