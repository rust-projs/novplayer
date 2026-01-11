//! Player Engine - FFmpeg-based media playback implementation
//! 
//! Multi-threaded architecture:
//! - Demux Thread: Reads packets and routes to audio/video queues
//! - Audio Thread: Decodes audio and plays via rodio (acts as master clock)
//! - Video sync: Frames synced to audio position

use std::sync::{Arc, RwLock};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use std::path::PathBuf;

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
#[derive(Debug)]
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

/// Shared player state
struct SharedState {
    playing: AtomicBool,
    paused: AtomicBool,
    // Audio position in microseconds (wrapped in Arc for sharing with AudioSource)
    audio_position_us: Arc<AtomicU64>,
    duration: RwLock<f64>,
    volume: RwLock<f32>,
}

impl SharedState {
    fn new() -> Self {
        Self {
            playing: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            audio_position_us: Arc::new(AtomicU64::new(0)),
            duration: RwLock::new(0.0),
            volume: RwLock::new(1.0),
        }
    }
    
    fn get_audio_position(&self) -> f64 {
        self.audio_position_us.load(Ordering::Relaxed) as f64 / 1_000_000.0
    }
    
    fn set_audio_position(&self, secs: f64) {
        self.audio_position_us.store((secs * 1_000_000.0) as u64, Ordering::Relaxed);
    }
    
    fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed) && !self.paused.load(Ordering::Relaxed)
    }
}

/// Main Player Engine
pub struct PlayerEngine {
    command_tx: Sender<Command>,
    video_rx: Receiver<VideoFrame>,
    
    // Shared state
    shared: Arc<SharedState>,
    
    // Audio handle (kept alive)
    _stream: OutputStream,
    audio_handle: rodio::OutputStreamHandle,
    
    // Current frame buffer
    last_frame: Option<VideoFrame>,
}

impl PlayerEngine {
    pub fn new() -> Result<Self> {
        ffmpeg::init().map_err(|e| PlayerError(format!("FFmpeg init failed: {}", e)))?;

        let (command_tx, command_rx) = unbounded();
        let (video_tx, video_rx) = bounded(10); // Buffer 10 frames for smoother playback
        
        // Initialize rodio
        let (_stream, audio_handle) = OutputStream::try_default()
            .map_err(|e| PlayerError(format!("Audio init failed: {}", e)))?;

        let shared = Arc::new(SharedState::new());
        let shared_clone = shared.clone();
        let audio_handle_clone = audio_handle.clone();

        // Spawn main player thread
        thread::spawn(move || {
            if let Err(e) = player_main_thread(
                command_rx, 
                video_tx, 
                shared_clone,
                audio_handle_clone
            ) {
                tracing::error!("Player thread crashed: {}", e);
            }
        });

        Ok(Self {
            command_tx,
            video_rx,
            shared,
            _stream,
            audio_handle,
            last_frame: None,
        })
    }
    
    pub fn load_file(&mut self, path: &str) -> Result<Duration> {
         self.command_tx.send(Command::Load(path.to_string()))
             .map_err(|_| PlayerError("Send failed".to_string()))?;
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
    
    pub fn seek_relative(&mut self, delta: f64) -> Result<()> {
        let current = self.get_position().unwrap_or(0.0);
        self.seek_to(current + delta)
    }
    
    pub fn get_position(&self) -> Result<f64> {
        Ok(self.shared.get_audio_position())
    }
    
    pub fn get_duration(&self) -> Result<f64> {
        Ok(*self.shared.duration.read().unwrap())
    }
    
    pub fn is_playing(&self) -> bool {
        self.shared.is_playing()
    }
    
    pub fn is_ended(&self) -> bool {
        if let (Ok(pos), Ok(dur)) = (self.get_position(), self.get_duration()) {
            dur > 0.0 && pos >= dur - 0.5
        } else {
            false
        }
    }
    
    pub fn update_video_needed(&self) -> bool {
         !self.video_rx.is_empty()
    }
    
    pub fn render(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        match self.video_rx.try_recv() {
            Ok(frame) => {
                self.last_frame = Some(frame);
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => return None,
        }
        
        if let Some(frame) = &self.last_frame {
            Some((frame.width, frame.height, frame.data.clone()))
        } else {
            None
        }
    }
    
    pub fn get_metadata(&self) -> MediaMetadata {
        MediaMetadata::default()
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

// ============================================================================
// Internal Thread Logic
// ============================================================================

/// Audio sample with position tracking
struct AudioSample {
    sample: f32,
    position_us: u64, // Position in microseconds
}

/// Main player thread - manages demuxing and spawns audio thread
fn player_main_thread(
    rx: Receiver<Command>,
    video_tx: Sender<VideoFrame>,
    shared: Arc<SharedState>,
    audio_handle: rodio::OutputStreamHandle,
) -> anyhow::Result<()> {
    
    let mut sink: Option<Sink> = None;
    let mut demuxer: Option<ffmpeg::format::context::Input> = None;
    let mut video_decoder: Option<VideoDecoder> = None;
    let mut audio_decoder: Option<AudioDecoder> = None;
    let mut audio_sample_tx: Option<Sender<f32>> = None;
    
    loop {
        // 1. Process Commands (non-blocking)
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                Command::Load(path) => {
                    tracing::info!("Loading file: {}", path);
                    
                    // Stop previous playback
                    if let Some(s) = sink.take() { s.stop(); }
                    demuxer = None;
                    video_decoder = None;
                    audio_decoder = None;
                    audio_sample_tx = None;
                    shared.playing.store(false, Ordering::Relaxed);
                    shared.set_audio_position(0.0);
                    
                    match ffmpeg::format::input(&PathBuf::from(&path)) {
                        Ok(input) => {
                            // Get duration
                            let dur = input.duration() as f64 / ffmpeg::ffi::AV_TIME_BASE as f64;
                            *shared.duration.write().unwrap() = dur;
                            
                            // Setup Audio - large buffer (5 seconds)
                            let (sample_tx, sample_rx) = bounded(48000 * 2 * 5);
                            audio_sample_tx = Some(sample_tx);
                            
                            if let Ok(adec) = AudioDecoder::new(&input) {
                                let sample_rate = adec.sample_rate();
                                let channels = adec.channels();
                                
                                if let Ok(new_sink) = Sink::try_new(&audio_handle) {
                                    // Use position tracker so audio playback updates position
                                    let source = AudioSource::with_position_tracker(
                                        sample_rx, 
                                        sample_rate, 
                                        channels,
                                        shared.audio_position_us.clone()
                                    );
                                    new_sink.append(source);
                                    new_sink.set_volume(*shared.volume.read().unwrap());
                                    new_sink.play();
                                    sink = Some(new_sink);
                                }
                                audio_decoder = Some(adec);
                            }

                            // Setup Video
                            if let Ok(vdec) = VideoDecoder::new(&input, 1280, 720) {
                                video_decoder = Some(vdec);
                            }

                            demuxer = Some(input);
                            shared.playing.store(true, Ordering::Relaxed);
                            shared.paused.store(false, Ordering::Relaxed);
                        }
                        Err(e) => {
                            tracing::error!("Failed to open file: {}", e);
                        }
                    }
                }
                Command::Play => {
                    if let Some(s) = &sink { s.play(); }
                    shared.paused.store(false, Ordering::Relaxed);
                }
                Command::Pause => {
                    if let Some(s) = &sink { s.pause(); }
                    shared.paused.store(true, Ordering::Relaxed);
                }
                Command::Stop => {
                    if let Some(s) = &sink { s.stop(); }
                    shared.playing.store(false, Ordering::Relaxed);
                    demuxer = None;
                    video_decoder = None;
                    audio_decoder = None;
                }
                Command::Seek(pos) => {
                    if let Some(input) = &mut demuxer {
                        let ts = (pos * ffmpeg::ffi::AV_TIME_BASE as f64) as i64;
                        let _ = input.seek(ts, ..ts);
                        shared.set_audio_position(pos);
                        
                        // Flush decoders
                        if let Some(vdec) = &mut video_decoder {
                            vdec.flush();
                        }
                        if let Some(adec) = &mut audio_decoder {
                            adec.flush();
                        }
                    }
                }
                Command::Volume(vol) => {
                    *shared.volume.write().unwrap() = vol;
                    if let Some(s) = &sink { s.set_volume(vol); }
                }
                Command::Resize(w, h) => {
                    if let Some(vdec) = &mut video_decoder {
                        let _ = vdec.resize(w, h);
                    }
                }
                Command::Shutdown => return Ok(()),
            }
        }
        
        // 2. Decode Loop
        if shared.is_playing() {
            if let Some(input) = &mut demuxer {
                // Process packets
                match input.packets().next() {
                    Some((stream, packet)) => {
                        let stream_idx = packet.stream();
                        let time_base = stream.time_base();
                        
                        // === AUDIO ===
                        if let Some(adec) = &mut audio_decoder {
                            if stream_idx == adec.stream_index() {
                                if adec.send_packet(&packet).is_ok() {
                                    let mut frame = ffmpeg::util::frame::Audio::empty();
                                    while adec.receive_frame(&mut frame).is_ok() {
                                        // Update position from audio
                                        let pts = frame.pts().unwrap_or(0) as f64 * f64::from(time_base);
                                        shared.set_audio_position(pts);
                                        
                                        // Resample and send to audio output
                                        if let Some(tx) = &audio_sample_tx {
                                            if let Ok(samples) = adec.get_samples(&frame) {
                                                for s in samples {
                                                    // Non-blocking - drop samples if buffer full
                                                    let _ = tx.try_send(s);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        
                        // === VIDEO ===
                        if let Some(vdec) = &mut video_decoder {
                            if stream_idx == vdec.stream_index() {
                                if vdec.send_packet(&packet).is_ok() {
                                    let mut frame = ffmpeg::util::frame::Video::empty();
                                    while vdec.receive_frame(&mut frame).is_ok() {
                                        let pts = frame.pts().unwrap_or(0) as f64 * f64::from(time_base);
                                        
                                        // Sync to audio - drop old frames, wait for future frames
                                        let audio_pos = shared.get_audio_position();
                                        
                                        // Drop frames that are too old (>250ms behind audio)
                                        if pts < audio_pos - 0.25 {
                                            continue;
                                        }
                                        
                                        // Wait for frames that are in the future
                                        if pts > audio_pos + 0.04 {
                                            let wait_time = ((pts - audio_pos) * 1000.0).min(100.0) as u64;
                                            if wait_time > 5 {
                                                thread::sleep(Duration::from_millis(wait_time));
                                            }
                                        }
                                        
                                        // Get frame data
                                        let data = frame.data(0);
                                        let linesize = frame.stride(0);
                                        let width = frame.width();
                                        let height = frame.height();
                                        
                                        let mut buf = Vec::with_capacity((width * height * 4) as usize);
                                        for chunk in data.chunks(linesize).take(height as usize) {
                                            buf.extend_from_slice(&chunk[..(width * 4) as usize]);
                                        }

                                        let video_frame = VideoFrame {
                                            data: buf,
                                            width,
                                            height,
                                            pts,
                                        };
                                        
                                        // Non-blocking send, drop if buffer full
                                        let _ = video_tx.try_send(video_frame);
                                    }
                                }
                            }
                        }
                    }
                    None => {
                        // End of stream
                        thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        } else {
            // Not playing, sleep to avoid busy loop
            thread::sleep(Duration::from_millis(10));
        }
    }
}
