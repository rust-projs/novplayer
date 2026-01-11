use rodio::Source;
use std::time::Duration;
use crossbeam_channel::Receiver;

/// Audio source for rodio that reads from a crossbeam receiver
pub struct AudioSource {
    receiver: Receiver<f32>,
    sample_rate: u32,
    channels: u16,
}

impl AudioSource {
    pub fn new(receiver: Receiver<f32>, sample_rate: u32, channels: u16) -> Self {
        Self {
            receiver,
            sample_rate,
            channels,
        }
    }
}

impl Iterator for AudioSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        // Blocking receive is acceptable here as rodio runs this in a separate thread.
        // If the decoder is too slow, this will block and audio will stutter (underrun),
        // which is expected behavior for now.
        self.receiver.recv().ok()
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
