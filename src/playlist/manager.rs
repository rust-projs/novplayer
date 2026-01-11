//! Playlist Manager - Track list and navigation

use std::path::PathBuf;

/// Repeat mode for playlist
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepeatMode {
    /// No repeat
    #[default]
    Off,
    /// Repeat entire playlist
    All,
    /// Repeat current track
    One,
}

/// Playlist manager for track navigation
#[derive(Debug, Clone)]
pub struct PlaylistManager {
    /// List of file paths
    tracks: Vec<PathBuf>,
    /// Current track index
    current_index: Option<usize>,
    /// Shuffle mode
    shuffle: bool,
    /// Repeat mode
    repeat: RepeatMode,
    /// Shuffle order (indices into tracks)
    shuffle_order: Vec<usize>,
    /// Current position in shuffle order
    shuffle_position: usize,
}

impl Default for PlaylistManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PlaylistManager {
    /// Create a new empty playlist
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            current_index: None,
            shuffle: false,
            repeat: RepeatMode::Off,
            shuffle_order: Vec::new(),
            shuffle_position: 0,
        }
    }

    /// Add a track to the playlist
    pub fn add(&mut self, path: PathBuf) {
        // Check if already exists
        if !self.tracks.contains(&path) {
            self.tracks.push(path);
            self.regenerate_shuffle();
        }
        
        // Set as current if this is the only track
        if self.tracks.len() == 1 {
            self.current_index = Some(0);
        }
    }

    /// Add multiple tracks
    pub fn add_many(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            self.add(path);
        }
    }

    /// Remove a track by index
    pub fn remove(&mut self, index: usize) {
        if index < self.tracks.len() {
            self.tracks.remove(index);
            
            // Adjust current index
            if let Some(current) = self.current_index {
                if index == current {
                    self.current_index = if self.tracks.is_empty() {
                        None
                    } else if current >= self.tracks.len() {
                        Some(self.tracks.len() - 1)
                    } else {
                        Some(current)
                    };
                } else if index < current {
                    self.current_index = Some(current - 1);
                }
            }
            
            self.regenerate_shuffle();
        }
    }

    /// Clear the playlist
    pub fn clear(&mut self) {
        self.tracks.clear();
        self.current_index = None;
        self.shuffle_order.clear();
        self.shuffle_position = 0;
    }

    /// Get the current track
    pub fn current(&self) -> Option<PathBuf> {
        self.current_index.map(|i| self.tracks[i].clone())
    }

    /// Get the current track index
    pub fn current_index(&self) -> Option<usize> {
        self.current_index
    }

    /// Set the current track by index
    pub fn set_current(&mut self, index: usize) {
        if index < self.tracks.len() {
            self.current_index = Some(index);
            
            // Update shuffle position
            if self.shuffle {
                if let Some(pos) = self.shuffle_order.iter().position(|&i| i == index) {
                    self.shuffle_position = pos;
                }
            }
        }
    }

    /// Move to the next track and return it
    pub fn next(&mut self) -> Option<PathBuf> {
        if self.tracks.is_empty() {
            return None;
        }

        let current = self.current_index.unwrap_or(0);

        let next_index = if self.shuffle {
            self.shuffle_position += 1;
            if self.shuffle_position >= self.shuffle_order.len() {
                match self.repeat {
                    RepeatMode::All => {
                        self.regenerate_shuffle();
                        self.shuffle_position = 0;
                        Some(self.shuffle_order[0])
                    }
                    RepeatMode::One => Some(current),
                    RepeatMode::Off => None,
                }
            } else {
                Some(self.shuffle_order[self.shuffle_position])
            }
        } else {
            match self.repeat {
                RepeatMode::One => Some(current),
                RepeatMode::All => Some((current + 1) % self.tracks.len()),
                RepeatMode::Off => {
                    if current + 1 < self.tracks.len() {
                        Some(current + 1)
                    } else {
                        None
                    }
                }
            }
        };

        if let Some(idx) = next_index {
            self.current_index = Some(idx);
            Some(self.tracks[idx].clone())
        } else {
            None
        }
    }

    /// Move to the previous track and return it
    pub fn previous(&mut self) -> Option<PathBuf> {
        if self.tracks.is_empty() {
            return None;
        }

        let current = self.current_index.unwrap_or(0);

        let prev_index = if self.shuffle {
            if self.shuffle_position > 0 {
                self.shuffle_position -= 1;
                Some(self.shuffle_order[self.shuffle_position])
            } else {
                match self.repeat {
                    RepeatMode::All => {
                        self.shuffle_position = self.shuffle_order.len() - 1;
                        Some(self.shuffle_order[self.shuffle_position])
                    }
                    RepeatMode::One => Some(current),
                    RepeatMode::Off => Some(current),
                }
            }
        } else {
            match self.repeat {
                RepeatMode::One => Some(current),
                RepeatMode::All => {
                    Some(if current == 0 {
                        self.tracks.len() - 1
                    } else {
                        current - 1
                    })
                }
                RepeatMode::Off => {
                    if current > 0 {
                        Some(current - 1)
                    } else {
                        Some(0)
                    }
                }
            }
        };

        if let Some(idx) = prev_index {
            self.current_index = Some(idx);
            Some(self.tracks[idx].clone())
        } else {
            None
        }
    }

    /// Toggle shuffle mode
    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        if self.shuffle {
            self.regenerate_shuffle();
        }
    }

    /// Set shuffle mode
    pub fn set_shuffle(&mut self, enabled: bool) {
        if self.shuffle != enabled {
            self.toggle_shuffle();
        }
    }

    /// Is shuffle enabled
    pub fn is_shuffle(&self) -> bool {
        self.shuffle
    }

    /// Cycle repeat mode
    pub fn cycle_repeat(&mut self) {
        self.repeat = match self.repeat {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        };
    }

    /// Set repeat mode
    pub fn set_repeat(&mut self, mode: RepeatMode) {
        self.repeat = mode;
    }

    /// Get current repeat mode
    pub fn repeat_mode(&self) -> RepeatMode {
        self.repeat
    }

    /// Get all tracks
    pub fn tracks(&self) -> &[PathBuf] {
        &self.tracks
    }

    /// Get track count
    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    /// Is playlist empty
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    /// Regenerate shuffle order
    fn regenerate_shuffle(&mut self) {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};

        if self.tracks.is_empty() {
            self.shuffle_order.clear();
            return;
        }

        self.shuffle_order = (0..self.tracks.len()).collect();
        
        // Simple Fisher-Yates shuffle using system time as seed
        let hasher = RandomState::new();
        let mut rng_state = hasher.build_hasher().finish();
        
        for i in (1..self.shuffle_order.len()).rev() {
            rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let j = (rng_state as usize) % (i + 1);
            self.shuffle_order.swap(i, j);
        }

        self.shuffle_position = 0;
    }

    /// Move track from one position to another
    pub fn move_track(&mut self, from: usize, to: usize) {
        if from < self.tracks.len() && to < self.tracks.len() && from != to {
            let track = self.tracks.remove(from);
            self.tracks.insert(to, track);
            
            // Adjust current index
            if let Some(current) = self.current_index {
                if current == from {
                    self.current_index = Some(to);
                } else if from < current && to >= current {
                    self.current_index = Some(current - 1);
                } else if from > current && to <= current {
                    self.current_index = Some(current + 1);
                }
            }
            
            self.regenerate_shuffle();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_navigate() {
        let mut playlist = PlaylistManager::new();
        
        playlist.add(PathBuf::from("/video1.mp4"));
        playlist.add(PathBuf::from("/video2.mp4"));
        playlist.add(PathBuf::from("/video3.mp4"));
        
        assert_eq!(playlist.len(), 3);
        assert_eq!(playlist.current_index(), Some(0));
        
        let next = playlist.next();
        assert!(next.is_some());
        assert_eq!(playlist.current_index(), Some(1));
        
        let prev = playlist.previous();
        assert!(prev.is_some());
        assert_eq!(playlist.current_index(), Some(0));
    }

    #[test]
    fn test_repeat_all() {
        let mut playlist = PlaylistManager::new();
        playlist.add(PathBuf::from("/video1.mp4"));
        playlist.add(PathBuf::from("/video2.mp4"));
        playlist.set_repeat(RepeatMode::All);
        
        playlist.set_current(1);
        let next = playlist.next();
        assert!(next.is_some());
        assert_eq!(playlist.current_index(), Some(0)); // Wrapped around
    }
}
