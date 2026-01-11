//! Audio Equalizer - Preset profiles and custom settings

/// Equalizer preset profiles
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqualizerPreset {
    /// Flat - no modification
    Flat,
    /// Rock - enhanced mids and highs
    Rock,
    /// Pop - enhanced bass and presence
    Pop,
    /// Classical - wide range, subtle enhancement
    Classical,
    /// Bass Boost - enhanced low frequencies
    BassBoost,
    /// Treble Boost - enhanced high frequencies
    TrebleBoost,
    /// Vocal - enhanced mid frequencies for speech
    Vocal,
    /// Custom - user-defined settings
    Custom,
}

impl Default for EqualizerPreset {
    fn default() -> Self {
        Self::Flat
    }
}

impl EqualizerPreset {
    /// Get the 10-band EQ values for this preset
    /// Frequencies: 32Hz, 64Hz, 125Hz, 250Hz, 500Hz, 1kHz, 2kHz, 4kHz, 8kHz, 16kHz
    /// Values in dB (-12 to +12)
    pub fn get_bands(&self) -> [f32; 10] {
        match self {
            Self::Flat => [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            
            Self::Rock => [
                5.0,   // 32Hz - deep bass
                4.0,   // 64Hz - bass
                3.0,   // 125Hz - low mid
                1.0,   // 250Hz
                -1.0,  // 500Hz - cut mud
                2.0,   // 1kHz
                4.0,   // 2kHz - presence
                5.0,   // 4kHz - attack
                4.0,   // 8kHz - brilliance
                3.0,   // 16kHz - air
            ],
            
            Self::Pop => [
                -1.0,  // 32Hz
                1.0,   // 64Hz
                4.0,   // 125Hz - punch
                5.0,   // 250Hz - warmth
                3.0,   // 500Hz
                1.0,   // 1kHz
                2.0,   // 2kHz
                4.0,   // 4kHz - clarity
                4.0,   // 8kHz
                2.0,   // 16kHz
            ],
            
            Self::Classical => [
                0.0,   // 32Hz
                0.0,   // 64Hz
                0.0,   // 125Hz
                -1.0,  // 250Hz
                -1.0,  // 500Hz
                0.0,   // 1kHz
                2.0,   // 2kHz
                3.0,   // 4kHz - detail
                3.0,   // 8kHz
                2.0,   // 16kHz
            ],
            
            Self::BassBoost => [
                8.0,   // 32Hz - sub bass
                7.0,   // 64Hz - bass
                5.0,   // 125Hz
                3.0,   // 250Hz
                0.0,   // 500Hz
                0.0,   // 1kHz
                0.0,   // 2kHz
                0.0,   // 4kHz
                0.0,   // 8kHz
                0.0,   // 16kHz
            ],
            
            Self::TrebleBoost => [
                0.0,   // 32Hz
                0.0,   // 64Hz
                0.0,   // 125Hz
                0.0,   // 250Hz
                0.0,   // 500Hz
                1.0,   // 1kHz
                3.0,   // 2kHz
                5.0,   // 4kHz
                7.0,   // 8kHz
                8.0,   // 16kHz
            ],
            
            Self::Vocal => [
                -2.0,  // 32Hz - reduce rumble
                -1.0,  // 64Hz
                0.0,   // 125Hz
                2.0,   // 250Hz - body
                4.0,   // 500Hz - fundamental
                4.0,   // 1kHz - presence
                3.0,   // 2kHz - clarity
                2.0,   // 4kHz
                0.0,   // 8kHz
                -1.0,  // 16kHz
            ],
            
            Self::Custom => [0.0; 10], // Default custom is flat
        }
    }

    /// Get a user-friendly name for the preset
    pub fn name(&self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::Rock => "Rock",
            Self::Pop => "Pop",
            Self::Classical => "Classical",
            Self::BassBoost => "Bass Boost",
            Self::TrebleBoost => "Treble Boost",
            Self::Vocal => "Vocal",
            Self::Custom => "Custom",
        }
    }

    /// Get all available presets
    pub fn all() -> &'static [EqualizerPreset] {
        &[
            Self::Flat,
            Self::Rock,
            Self::Pop,
            Self::Classical,
            Self::BassBoost,
            Self::TrebleBoost,
            Self::Vocal,
        ]
    }
}

/// Equalizer band frequencies (Hz)
pub const EQ_FREQUENCIES: [u32; 10] = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

/// Equalizer band labels for display
pub const EQ_LABELS: [&str; 10] = ["32", "64", "125", "250", "500", "1K", "2K", "4K", "8K", "16K"];
