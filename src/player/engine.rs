//! Player Engine - libmpv wrapper for media playback

use std::time::Duration;

/// Player error type
#[derive(Debug, Clone)]
pub struct PlayerError(pub String);

impl std::fmt::Display for PlayerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for PlayerError {}

pub type Result<T> = std::result::Result<T, PlayerError>;

/// Media player engine wrapping libmpv
pub struct PlayerEngine {
    /// mpv context
    mpv: libmpv2::Mpv,
    /// Current file path
    current_file: Option<String>,
}

impl PlayerEngine {
    /// Create a new player engine
    pub fn new() -> Result<Self> {
        let mpv = libmpv2::Mpv::new().map_err(|e| PlayerError(format!("Failed to create mpv context: {:?}", e)))?;
        
        // Configure mpv for video playback
        // NOTE: We don't set "vo" to "libmpv" yet as we haven't implemented the render context.
        // This will cause mpv to create its own window which is fine for verification.
        // mpv.set_property("vo", "libmpv").map_err(|e| tracing::warn!("Failed to set vo: {:?}", e)).ok();
        
        if let Err(e) = mpv.set_property("hwdec", "auto") {
             tracing::warn!("Failed to set hwdec: {:?}", e);
        }
        if let Err(e) = mpv.set_property("keep-open", "yes") {
            tracing::warn!("Failed to set keep-open: {:?}", e);
        }
        if let Err(e) = mpv.set_property("idle", "yes") {
            tracing::warn!("Failed to set idle: {:?}", e);
        }
        
        // Audio configuration
        if let Err(e) = mpv.set_property("volume-max", 150i64) {
            tracing::warn!("Failed to set volume-max: {:?}", e);
        }
        
        // Subtitle defaults
        if let Err(e) = mpv.set_property("sub-auto", "fuzzy") {
             tracing::warn!("Failed to set sub-auto: {:?}", e);
        }
        if let Err(e) = mpv.set_property("sub-visibility", "yes") {
             tracing::warn!("Failed to set sub-visibility: {:?}", e);
        }
        
        // Enable detailed logging to stdout/stderr so we can debug libmpv issues
        if let Err(e) = mpv.set_property("msg-level", "all=info") {
            tracing::warn!("Failed to set msg-level: {:?}", e);
        }
        
        tracing::info!("mpv player engine initialized");

        Ok(Self {
            mpv,
            current_file: None,
        })
    }

    /// Load a media file
    pub fn load_file(&mut self, path: &str) -> Result<Duration> {
        tracing::info!("Loading file: {}", path);
        
        // Ensure path is absolute and potentially URL-prefixed to avoid ambiguity
        // If it already starts with http/https/file, leave it. Otherwise prepend file://
        let load_path = if path.contains("://") {
            path.to_string()
        } else {
            // Check if path is absolute, if not make it absolute (though we expect absolute paths from UI)
            // Ideally we should use std::fs::canonicalize but for now just prepend file://
            if path.starts_with('/') {
                 format!("file://{}", path)
            } else {
                 path.to_string()
            }
        };

        tracing::debug!("Executing command: loadfile {}", load_path);
        
        // Since libmpv2 concatenates args with spaces, we MUST quote arguments 
        // that might contain spaces.
        let quoted_path = if load_path.contains(' ') && !load_path.starts_with('"') {
            format!("\"{}\"", load_path)
        } else {
            load_path
        };
        
        let replace_arg = "\"replace\""; // Quote this too just to be safe

        tracing::debug!("Executing quoted command: loadfile {} {}", quoted_path, replace_arg);
        
        self.mpv
            .command("loadfile", &[&quoted_path, replace_arg])
            .map_err(|e| PlayerError(format!("Failed to load file: {:?}", e)))?;
        
        self.current_file = Some(path.to_string());
        
        // Wait for file to load and get duration
        std::thread::sleep(Duration::from_millis(100));
        
        let duration = self.get_duration().unwrap_or(0.0);
        
        Ok(Duration::from_secs_f64(duration))
    }

    /// Start or resume playback
    pub fn play(&mut self) -> Result<()> {
        self.mpv.set_property("pause", false)
            .map_err(|e| PlayerError(format!("Failed to play: {:?}", e)))
    }

    /// Pause playback
    pub fn pause(&mut self) -> Result<()> {
        self.mpv.set_property("pause", true)
            .map_err(|e| PlayerError(format!("Failed to pause: {:?}", e)))
    }

    /// Stop playback
    pub fn stop(&mut self) -> Result<()> {
        self.mpv.command("stop", &[])
            .map_err(|e| PlayerError(format!("Failed to stop: {:?}", e)))?;
        self.current_file = None;
        Ok(())
    }

    /// Seek to absolute position in seconds
    pub fn seek_to(&mut self, position: f64) -> Result<()> {
        self.mpv
            .command("seek", &[&position.to_string(), "absolute"])
            .map_err(|e| PlayerError(format!("Failed to seek: {:?}", e)))
    }

    /// Seek relative to current position
    pub fn seek_relative(&mut self, delta: f64) -> Result<()> {
        self.mpv
            .command("seek", &[&delta.to_string(), "relative"])
            .map_err(|e| PlayerError(format!("Failed to seek: {:?}", e)))
    }

    /// Set volume (0.0 to 1.0, can exceed for boost)
    pub fn set_volume(&mut self, volume: f32) -> Result<()> {
        let vol_percent = (volume * 100.0) as i64;
        self.mpv.set_property("volume", vol_percent)
            .map_err(|e| PlayerError(format!("Failed to set volume: {:?}", e)))
    }

    /// Get current volume
    pub fn get_volume(&self) -> Result<f32> {
        let vol: i64 = self.mpv.get_property("volume").unwrap_or(100);
        Ok(vol as f32 / 100.0)
    }

    /// Get current playback position in seconds
    pub fn get_position(&self) -> Result<f64> {
        let pos: f64 = self.mpv.get_property("time-pos").unwrap_or(0.0);
        Ok(pos)
    }

    /// Get total duration in seconds
    pub fn get_duration(&self) -> Result<f64> {
        let dur: f64 = self.mpv.get_property("duration").unwrap_or(0.0);
        Ok(dur)
    }

    /// Check if media is currently playing
    pub fn is_playing(&self) -> bool {
        !self.mpv.get_property::<bool>("pause").unwrap_or(true)
    }

    /// Check if playback has ended
    pub fn is_ended(&self) -> bool {
        matches!(
            self.mpv.get_property::<bool>("eof-reached"),
            Ok(true)
        )
    }

    /// Get available subtitle tracks
    pub fn get_subtitle_tracks(&self) -> Vec<String> {
        let count: i64 = self.mpv.get_property("sub-count").unwrap_or(0);
        let mut tracks = Vec::new();
        
        for i in 0..count {
            let title = self
                .mpv
                .get_property::<String>(&format!("track-list/{}/title", i))
                .unwrap_or_else(|_| format!("Track {}", i + 1));
            tracks.push(title);
        }
        
        tracks
    }

    /// Set subtitle track (None to disable)
    pub fn set_subtitle_track(&mut self, track: Option<usize>) -> Result<()> {
        match track {
            Some(idx) => {
                let _ = self.mpv.set_property("sid", (idx + 1) as i64);
                let _ = self.mpv.set_property("sub-visibility", true);
            }
            None => {
                let _ = self.mpv.set_property("sub-visibility", false);
            }
        }
        Ok(())
    }

    /// Load external subtitle file
    pub fn load_subtitle_file(&mut self, path: &str) -> Result<()> {
        self.mpv
            .command("sub-add", &[path])
            .map_err(|e| PlayerError(format!("Failed to load subtitle file: {:?}", e)))
    }

    /// Set subtitle delay in seconds (positive = delay, negative = advance)
    pub fn set_subtitle_delay(&mut self, delay: f64) -> Result<()> {
        self.mpv.set_property("sub-delay", delay)
            .map_err(|e| PlayerError(format!("Failed to set subtitle delay: {:?}", e)))
    }

    /// Set playback speed (1.0 = normal)
    pub fn set_speed(&mut self, speed: f64) -> Result<()> {
        self.mpv.set_property("speed", speed)
            .map_err(|e| PlayerError(format!("Failed to set speed: {:?}", e)))
    }

    /// Set audio equalizer (10-band)
    /// Values should be in dB (-12 to +12)
    pub fn set_equalizer(&mut self, bands: &[f32; 10]) -> Result<()> {
        // mpv uses af=equalizer filter
        // Format: equalizer=f=freq:width_type=o:width=1:g=gain
        // Frequencies: 32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000
        
        let frequencies = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
        
        let filter_parts: Vec<String> = frequencies
            .iter()
            .zip(bands.iter())
            .map(|(freq, gain)| {
                format!("equalizer=f={}:width_type=o:width=1:g={:.1}", freq, gain)
            })
            .collect();
        
        let filter_string = filter_parts.join(",");
        
        // Clear existing audio filters first
        let _ = self.mpv.set_property("af", "");
        
        // Apply new equalizer
        self.mpv.set_property("af", filter_string)
            .map_err(|e| PlayerError(format!("Failed to set equalizer: {:?}", e)))?;
        
        tracing::debug!("Applied EQ filter");
        
        Ok(())
    }

    /// Take a screenshot
    pub fn screenshot(&self, path: &str) -> Result<()> {
        self.mpv
            .command("screenshot-to-file", &[path, "video"])
            .map_err(|e| PlayerError(format!("Failed to take screenshot: {:?}", e)))
    }

    /// Get media metadata
    pub fn get_metadata(&self) -> MediaMetadata {
        MediaMetadata {
            title: self.mpv.get_property("media-title").ok(),
            artist: self.mpv.get_property("metadata/by-key/artist").ok(),
            album: self.mpv.get_property("metadata/by-key/album").ok(),
            width: self.mpv.get_property("width").ok(),
            height: self.mpv.get_property("height").ok(),
            fps: self.mpv.get_property("container-fps").ok(),
            codec: self.mpv.get_property("video-codec").ok(),
            audio_codec: self.mpv.get_property("audio-codec-name").ok(),
            bitrate: self.mpv.get_property("video-bitrate").ok(),
        }
    }
}

impl Drop for PlayerEngine {
    fn drop(&mut self) {
        tracing::info!("Shutting down player engine");
        let _ = self.stop();
    }
}

/// Media file metadata
#[derive(Debug, Clone, Default)]
pub struct MediaMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub fps: Option<f64>,
    pub codec: Option<String>,
    pub audio_codec: Option<String>,
    pub bitrate: Option<i64>,
}
