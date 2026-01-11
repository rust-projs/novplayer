//! Player Engine - FFmpeg-based media playback implementation

use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, Instant};
use std::path::PathBuf;
use std::collections::VecDeque;

use crossbeam_channel::{bounded, unbounded, Receiver, Sender, TryRecvError};
use parking_lot::Mutex as PMutex;
use ffmpeg_next as ffmpeg;
use rodio::{OutputStream, Sink};

use crate::player::decoder::{VideoDecoder, AudioDecoder};
use crate::player::audio::AudioSource;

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

/// Commands sent to the player thread
enum Command {
    Load(String),
    Play,
    Pause,
    Stop,
    Seek(f64), // Seconds
    Volume(f32),
    Resize(u32, u32),
    Shutdown,
}

/// Video frame data
pub struct VideoFrame {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub pts: f64,
}

/// Media metadata
#[derive(Debug, Clone, Default)]
pub struct MediaMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration: f64,
}

/// Main Player Engine
pub struct PlayerEngine {
    command_tx: Sender<Command>,
    video_rx: Receiver<VideoFrame>,
    
    // Shared state
    state: Arc<PMutex<EngineState>>,
    position: Arc<RwLock<f64>>, // Seconds
    duration: Arc<RwLock<f64>>, // Seconds
    
    // Audio handle (kept alive)
    _stream: OutputStream,
    audio_handle: rodio::OutputStreamHandle,
    
    // Current frame buffer
    last_frame: Option<VideoFrame>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum EngineState {
    Stopped,
    Playing,
    Paused,
    Loading,
}

impl PlayerEngine {
    pub fn new() -> Result<Self> {
        ffmpeg::init().map_err(|e| PlayerError(format!("FFmpeg init failed: {}", e)))?;

        let (command_tx, command_rx) = unbounded();
        let (video_tx, video_rx) = bounded(5); // Buffer 5 frames
        
        // Initialize rodio
        let (_stream, audio_handle) = OutputStream::try_default()
            .map_err(|e| PlayerError(format!("Audio init failed: {}", e)))?;

        let state = Arc::new(PMutex::new(EngineState::Stopped));
        let position = Arc::new(RwLock::new(0.0));
        let duration = Arc::new(RwLock::new(0.0));
        
        let state_clone = state.clone();
        let position_clone = position.clone();
        let duration_clone = duration.clone();
        let audio_handle_clone = audio_handle.clone();

        // Spawn decoder thread
        thread::spawn(move || {
            if let Err(e) = player_thread(
                command_rx, 
                video_tx, 
                state_clone,
                position_clone,
                duration_clone,
                audio_handle_clone
            ) {
                tracing::error!("Player thread crashed: {}", e);
            }
        });

        Ok(Self {
            command_tx,
            video_rx,
            state,
            position,
            duration,
            _stream,
            audio_handle,
            last_frame: None,
        })
    }
    
    pub fn load_file(&mut self, path: &str) -> Result<Duration> {
         self.command_tx.send(Command::Load(path.to_string()))
             .map_err(|_| PlayerError("Send failed".to_string()))?;
         
         // In a real app we might wait for metadata here, 
         // but for now we'll update asynchronously.
         // Return dummy 0 duration, app should poll metadata.
         Ok(Duration::ZERO)
    }
    
    pub fn play(&mut self) -> Result<()> {
        self.command_tx.send(Command::Play).map_err(|_| PlayerError("Send failed".to_string()))
    }
    
    pub fn pause(&mut self) -> Result<()> {
        self.command_tx.send(Command::Pause).map_err(|_| PlayerError("Send failed".to_string()))
    }
    
    pub fn stop(&mut self) -> Result<()> {
        self.command_tx.send(Command::Stop).map_err(|_| PlayerError("Send failed".to_string()))
    }
    
    pub fn seek_to(&mut self, pos: f64) -> Result<()> {
        self.command_tx.send(Command::Seek(pos)).map_err(|_| PlayerError("Send failed".to_string()))
    }
    
    pub fn set_volume(&mut self, vol: f32) -> Result<()> {
        self.command_tx.send(Command::Volume(vol)).map_err(|_| PlayerError("Send failed".to_string()))
    }
    
    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        self.command_tx.send(Command::Resize(width, height))
            .map_err(|_| PlayerError("Send failed".to_string()))
    }
    
    // Compatibility methods
    pub fn seek_relative(&mut self, delta: f64) -> Result<()> {
        let current = self.get_position().unwrap_or(0.0);
        self.seek_to(current + delta)
    }
    
    pub fn get_position(&self) -> Result<f64> {
        Ok(*self.position.read().unwrap())
    }
    
    pub fn get_duration(&self) -> Result<f64> {
        Ok(*self.duration.read().unwrap())
    }
    
    pub fn is_playing(&self) -> bool {
        *self.state.lock() == EngineState::Playing
    }
    
    pub fn is_ended(&self) -> bool {
        // Simple check
        if let (Ok(pos), Ok(dur)) = (self.get_position(), self.get_duration()) {
            dur > 0.0 && pos >= dur - 0.5
        } else {
            false
        }
    }
    
    pub fn update_video_needed(&self) -> bool {
         // Simple check: do we have a frame in the channel?
         !self.video_rx.is_empty()
    }
    
    pub fn render(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        // Try to get a new frame
        match self.video_rx.try_recv() {
            Ok(frame) => {
                self.last_frame = Some(frame);
            }
            Err(TryRecvError::Empty) => {} // Use last frame
            Err(TryRecvError::Disconnected) => return None,
        }
        
        if let Some(frame) = &self.last_frame {
            Some((frame.width, frame.height, frame.data.clone()))
        } else {
            None
        }
    }
    
    // Stubbed metadata
    pub fn get_metadata(&self) -> MediaMetadata {
        MediaMetadata::default() // TODO
    }
    pub fn get_subtitle_tracks(&self) -> Vec<String> { Vec::new() }
    pub fn set_subtitle_track(&mut self, _idx: Option<usize>) -> Result<()> { Ok(()) }
    pub fn set_equalizer(&mut self, _bands: &[f32; 10]) -> Result<()> { Ok(()) }
}

impl Drop for PlayerEngine {
    fn drop(&mut self) {
        let _ = self.command_tx.send(Command::Shutdown);
    }
}

// --- Internal Thread Logic ---

fn player_thread(
    rx: Receiver<Command>,
    video_tx: Sender<VideoFrame>,
    state: Arc<PMutex<EngineState>>,
    position: Arc<RwLock<f64>>,
    duration: Arc<RwLock<f64>>,
    audio_handle: rodio::OutputStreamHandle,
) -> anyhow::Result<()> {
    
    let mut sink: Option<Sink> = None;
    let mut demuxer: Option<ffmpeg::format::context::Input> = None;
    let mut video_decoder: Option<VideoDecoder> = None;
    let mut audio_decoder: Option<AudioDecoder> = None;
    let mut audio_sample_tx: Option<Sender<f32>> = None;
    
    // Timer for sync
    let mut start_time = Instant::now();
    let mut playback_start_pts = 0.0;
    let mut last_video_pts: f64 = 0.0;
    
    loop {
        // 1. Process Commands
        let current_state = *state.lock();
        let cmd = if current_state == EngineState::Playing {
            rx.try_recv().ok()
        } else {
            rx.recv().ok()
        };
        
        if let Some(command) = cmd {
            match command {
                Command::Load(path) => {
                    sink = None;
                    demuxer = None;
                    video_decoder = None;
                    audio_decoder = None;
                    audio_sample_tx = None;
                    
                    match ffmpeg::format::input(&PathBuf::from(&path)) {
                        Ok(input) => {
                            // Setup Audio - use large buffer to prevent underruns
                            let (sample_tx, sample_rx) = bounded(48000 * 2); // ~1 second of stereo audio
                            audio_sample_tx = Some(sample_tx);
                            
                            if let Ok(mut adec) = AudioDecoder::new(&input) {
                                 if let Ok(new_sink) = Sink::try_new(&audio_handle) {
                                     let source = AudioSource::new(
                                         sample_rx, 
                                         adec.resampler().output().rate,
                                         adec.resampler().output().channel_layout.channels() as u16
                                     );
                                     new_sink.append(source);
                                     new_sink.play();
                                     sink = Some(new_sink);
                                 }
                                 audio_decoder = Some(adec);
                            }

                            // Setup Video
                            if let Ok(vdec) = VideoDecoder::new(&input, 1280, 720) {
                                video_decoder = Some(vdec);
                            }

                            let dur = input.duration() as f64 / ffmpeg::ffi::AV_TIME_BASE as f64;
                            *duration.write().unwrap() = dur;
                            *position.write().unwrap() = 0.0;

                            demuxer = Some(input);
                            *state.lock() = EngineState::Playing;
                            start_time = Instant::now();
                            playback_start_pts = 0.0;
                        }
                        Err(e) => {
                            tracing::error!("Failed to open file: {}", e);
                            *state.lock() = EngineState::Stopped;
                        }
                    }
                }
                Command::Play => {
                    if let Some(s) = &sink { s.play(); }
                    *state.lock() = EngineState::Playing;
                    start_time = Instant::now(); 
                }
                Command::Pause => {
                    if let Some(s) = &sink { s.pause(); }
                    *state.lock() = EngineState::Paused;
                }
                Command::Stop => {
                    if let Some(s) = &sink { s.stop(); }
                    *state.lock() = EngineState::Stopped;
                    demuxer = None;
                    video_decoder = None; 
                    audio_decoder = None;
                }
                Command::Seek(pos) => {
                    if let Some(input) = &mut demuxer {
                        let ts = (pos * ffmpeg::ffi::AV_TIME_BASE as f64) as i64;
                        let _ = input.seek(ts, ..ts);
                        
                        start_time = Instant::now();
                        playback_start_pts = pos;
                        *position.write().unwrap() = pos;
                    }
                }
                Command::Volume(vol) => {
                    if let Some(s) = &sink { s.set_volume(vol); }
                }
                Command::Resize(w, h) => {
                    if let Some(vdec) = &mut video_decoder {
                        if let Err(e) = vdec.resize(w, h) {
                             tracing::warn!("Failed to resize video decoder: {}", e);
                        }
                    }
                }
                Command::Shutdown => return Ok(()),
            }
        }
        
        // 2. Decode Loop - process multiple packets per iteration
        if *state.lock() == EngineState::Playing {
            if let Some(input) = &mut demuxer {
                 // Process up to 10 packets per loop to keep audio fed
                 for _ in 0..10 {
                     match input.packets().next() {
                         Some((stream, packet)) => {
                             let stream_idx = packet.stream();
                             
                             // Audio Packet - process first to keep audio buffer full
                             if let Some(adec) = &mut audio_decoder {
                                 if stream_idx == adec.stream_index() {
                                      if adec.send_packet(&packet).is_ok() {
                                          let mut frame = ffmpeg::util::frame::Audio::empty();
                                          while adec.decoder().receive_frame(&mut frame).is_ok() {
                                              // Update position from audio frame
                                              let time_base = stream.time_base();
                                              let pts = frame.pts().unwrap_or(0) as f64 * f64::from(time_base);
                                              *position.write().unwrap() = pts;

                                              let mut resampled = ffmpeg::util::frame::Audio::empty();
                                              let out_channels = adec.resampler().output().channel_layout.channels();
                                              resampled.set_channel_layout(ffmpeg::util::channel_layout::ChannelLayout::default(out_channels as i32));
                                              resampled.set_format(adec.resampler().output().format);
                                              resampled.set_rate(adec.resampler().output().rate);
                                              
                                              if let Ok(_) = adec.resampler().run(&frame, &mut resampled) {
                                                   if let Some(tx) = &audio_sample_tx {
                                                        if resampled.is_packed() {
                                                            let data = resampled.data(0);
                                                            let samples: &[f32] = unsafe {
                                                                std::slice::from_raw_parts(
                                                                    data.as_ptr() as *const f32,
                                                                    data.len() / 4
                                                                )
                                                            };
                                                            for s in samples {
                                                                let _ = tx.try_send(*s);
                                                            }
                                                        } else {
                                                            let channels = resampled.channels() as usize;
                                                            let samples_per_channel = resampled.samples();
                                                            let mut channel_data: Vec<&[f32]> = Vec::new();
                                                            for c in 0..channels {
                                                                let data = resampled.data(c);
                                                                let samples: &[f32] = unsafe {
                                                                    std::slice::from_raw_parts(data.as_ptr() as *const f32, data.len()/4)
                                                                };
                                                                channel_data.push(samples);
                                                            }
                                                            
                                                            for i in 0..samples_per_channel {
                                                                for c in 0..channels {
                                                                     if let Some(ch) = channel_data.get(c) { if let Some(s) = ch.get(i) { let _ = tx.try_send(*s); } }
                                                                }
                                                            }
                                                        }
                                                   }
                                              }
                                          }
                                      }
                                 }
                             }
                             
                             // Video Packet
                             if let Some(vdec) = &mut video_decoder {
                                 if stream_idx == vdec.stream_index() {
                                     if vdec.send_packet(&packet).is_ok() {
                                         let mut frame = ffmpeg::util::frame::Video::empty();
                                         while vdec.receive_frame(&mut frame).is_ok() {
                                             let time_base = stream.time_base();
                                             let pts = frame.pts().unwrap_or(0) as f64 * f64::from(time_base);
                                             
                                             // Wait until it's time to display this frame
                                             let elapsed = start_time.elapsed().as_secs_f64();
                                             let target = pts - playback_start_pts;
                                             if target > elapsed {
                                                 let wait = (target - elapsed).min(0.1); // Max wait 100ms
                                                 thread::sleep(Duration::from_secs_f64(wait));
                                             }
                                             
                                             // Only update position from video if no audio decoder
                                             if audio_decoder.is_none() {
                                                 *position.write().unwrap() = pts;
                                             }
                                             
                                             last_video_pts = pts;
                                             
                                             let data = frame.data(0);
                                             let linesize = frame.stride(0);
                                             let width = frame.width();
                                             let height = frame.height();
                                             
                                             let mut buf = Vec::with_capacity((width * height * 4) as usize);
                                             for chunk in data.chunks(linesize).take(height as usize) {
                                                 buf.extend_from_slice(&chunk[.. (width * 4) as usize]);
                                             }

                                             let video_frame = VideoFrame {
                                                 data: buf,
                                                 width,
                                                 height,
                                                 pts,
                                             };
                                             
                                             // Send frame - use blocking to ensure it's delivered
                                             let _ = video_tx.send(video_frame);
                                         }
                                     }
                                 }
                             }
                         }
                         None => break, // No more packets available
                     }
                 }
                 
                 // Small sleep to prevent busy-spinning and give audio time to play
                 thread::sleep(Duration::from_millis(5));
            }
        }
    }
}
