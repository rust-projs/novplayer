use rodio::Source;
use std::time::Duration;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use crossbeam_channel::Receiver;

/// Audio source for rodio that reads from a crossbeam receiver
/// and tracks playback position via samples consumed
pub struct AudioSource {
    receiver: Receiver<f32>,
    sample_rate: u32,
    channels: u16,
    samples_consumed: u64,
    position_tracker: Option<Arc<AtomicU64>>, // Position in microseconds
}

impl AudioSource {
    pub fn new(receiver: Receiver<f32>, sample_rate: u32, channels: u16) -> Self {
        Self {
            receiver,
            sample_rate,
            channels,
            samples_consumed: 0,
            position_tracker: None,
        }
    }
    
    /// Create with position tracking - position updated in microseconds
    pub fn with_position_tracker(
        receiver: Receiver<f32>, 
        sample_rate: u32, 
        channels: u16,
        position_tracker: Arc<AtomicU64>
    ) -> Self {
        Self {
            receiver,
            sample_rate,
            channels,
            samples_consumed: 0,
            position_tracker: Some(position_tracker),
        }
    }
    
    fn update_position(&mut self) {
        if let Some(tracker) = &self.position_tracker {
            // Calculate position: samples / (sample_rate * channels) = seconds
            // Convert to microseconds
            let samples_per_second = self.sample_rate as u64 * self.channels as u64;
            let position_us = (self.samples_consumed * 1_000_000) / samples_per_second;
            tracker.store(position_us, Ordering::Relaxed);
        }
    }
}

impl Iterator for AudioSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        // Blocking receive - rodio runs this in a separate thread
        match self.receiver.recv() {
            Ok(sample) => {
                self.samples_consumed += 1;
                // Update position every 1000 samples to reduce overhead
                if self.samples_consumed % 1000 == 0 {
                    self.update_position();
                }
                Some(sample)
            }
            Err(_) => None, // Channel closed
        }
    }
}

impl Source for AudioSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
