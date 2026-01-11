//! Media Format Detection

use std::path::Path;

/// Supported media formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaFormat {
    // Video formats
    Mkv,
    Mp4,
    Avi,
    Webm,
    Mov,
    Wmv,
    Flv,
    M2ts,
    Ts,
    
    // Audio formats
    Mp3,
    Flac,
    Wav,
    Ogg,
    M4a,
    Aac,
    Opus,
    
    // Playlist formats
    M3u,
    M3u8,
    Pls,
    
    // Unknown
    Unknown,
}

impl MediaFormat {
    /// Detect format from file extension
    pub fn from_path<P: AsRef<Path>>(path: P) -> Self {
        let extension = path
            .as_ref()
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        Self::from_extension(&extension)
    }

    /// Detect format from extension string
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            // Video
            "mkv" => Self::Mkv,
            "mp4" | "m4v" => Self::Mp4,
            "avi" => Self::Avi,
            "webm" => Self::Webm,
            "mov" | "qt" => Self::Mov,
            "wmv" => Self::Wmv,
            "flv" | "f4v" => Self::Flv,
            "m2ts" | "mts" => Self::M2ts,
            "ts" => Self::Ts,
            
            // Audio
            "mp3" => Self::Mp3,
            "flac" => Self::Flac,
            "wav" | "wave" => Self::Wav,
            "ogg" | "oga" => Self::Ogg,
            "m4a" => Self::M4a,
            "aac" => Self::Aac,
            "opus" => Self::Opus,
            
            // Playlist
            "m3u" => Self::M3u,
            "m3u8" => Self::M3u8,
            "pls" => Self::Pls,
            
            _ => Self::Unknown,
        }
    }

    /// Check if this is a video format
    pub fn is_video(&self) -> bool {
        matches!(
            self,
            Self::Mkv | Self::Mp4 | Self::Avi | Self::Webm | 
            Self::Mov | Self::Wmv | Self::Flv | Self::M2ts | Self::Ts
        )
    }

    /// Check if this is an audio format
    pub fn is_audio(&self) -> bool {
        matches!(
            self,
            Self::Mp3 | Self::Flac | Self::Wav | Self::Ogg |
            Self::M4a | Self::Aac | Self::Opus
        )
    }

    /// Check if this is a playlist format
    pub fn is_playlist(&self) -> bool {
        matches!(self, Self::M3u | Self::M3u8 | Self::Pls)
    }

    /// Check if this is a supported format
    pub fn is_supported(&self) -> bool {
        !matches!(self, Self::Unknown)
    }

    /// Get MIME type for the format
    pub fn mime_type(&self) -> &'static str {
        match self {
            Self::Mkv => "video/x-matroska",
            Self::Mp4 => "video/mp4",
            Self::Avi => "video/x-msvideo",
            Self::Webm => "video/webm",
            Self::Mov => "video/quicktime",
            Self::Wmv => "video/x-ms-wmv",
            Self::Flv => "video/x-flv",
            Self::M2ts | Self::Ts => "video/mp2t",
            Self::Mp3 => "audio/mpeg",
            Self::Flac => "audio/flac",
            Self::Wav => "audio/wav",
            Self::Ogg => "audio/ogg",
            Self::M4a => "audio/m4a",
            Self::Aac => "audio/aac",
            Self::Opus => "audio/opus",
            Self::M3u | Self::M3u8 => "application/x-mpegurl",
            Self::Pls => "audio/x-scpls",
            Self::Unknown => "application/octet-stream",
        }
    }

    /// Get all supported video extensions
    pub fn video_extensions() -> &'static [&'static str] {
        &["mkv", "mp4", "m4v", "avi", "webm", "mov", "qt", "wmv", "flv", "f4v", "m2ts", "mts", "ts"]
    }

    /// Get all supported audio extensions
    pub fn audio_extensions() -> &'static [&'static str] {
        &["mp3", "flac", "wav", "wave", "ogg", "oga", "m4a", "aac", "opus"]
    }

    /// Get all supported extensions
    pub fn all_extensions() -> Vec<&'static str> {
        let mut exts = Vec::new();
        exts.extend_from_slice(Self::video_extensions());
        exts.extend_from_slice(Self::audio_extensions());
        exts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_detection() {
        assert_eq!(MediaFormat::from_extension("mkv"), MediaFormat::Mkv);
        assert_eq!(MediaFormat::from_extension("MP4"), MediaFormat::Mp4);
        assert_eq!(MediaFormat::from_extension("mp3"), MediaFormat::Mp3);
        assert_eq!(MediaFormat::from_extension("xyz"), MediaFormat::Unknown);
    }

    #[test]
    fn test_format_classification() {
        assert!(MediaFormat::Mkv.is_video());
        assert!(MediaFormat::Mp3.is_audio());
        assert!(MediaFormat::M3u.is_playlist());
        assert!(!MediaFormat::Unknown.is_supported());
    }
}
