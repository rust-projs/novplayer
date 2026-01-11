//! Main Application State and Logic

use iced::widget::{button, center, column, container, row, slider, text, Space, image};
use iced::{keyboard, window, Color, Element, Length, Subscription, Task, Theme};
use std::path::PathBuf;
use std::time::Duration;

use crate::player::{PlayerEngine, PlayerState, PlaybackControls, EqualizerPreset};
use crate::playlist::PlaylistManager;
use crate::ui::theme::NovTheme;
use crate::utils::Config;

/// Main application state
pub struct NovPlayer {
    /// Media player engine
    player: PlayerEngine,
    /// Current player state
    state: PlayerState,
    /// Playlist manager
    playlist: PlaylistManager,
    /// User configuration
    config: Config,
    /// Current volume (0.0 - 1.0)
    volume: f32,
    /// Is muted
    muted: bool,
    /// Current playback position in seconds
    position: f64,
    /// Total duration in seconds
    duration: f64,
    /// Is fullscreen
    fullscreen: bool,
    /// Show controls overlay
    show_controls: bool,
    /// Show equalizer panel
    show_equalizer: bool,
    /// Current equalizer preset
    eq_preset: EqualizerPreset,
    /// Custom EQ bands (10 bands, -12 to +12 dB)
    eq_bands: [f32; 10],
    /// Available subtitle tracks
    subtitle_tracks: Vec<String>,
    /// Current subtitle track index (None = disabled)
    current_subtitle: Option<usize>,
    /// Error message to display
    error_message: Option<String>,
    /// Video frame handle
    video_handle: Option<image::Handle>,
    /// Video buffer (BGRA)
    video_buffer: Vec<u8>,
    /// Window dimensions
    width: u32,
    height: u32,
}

/// Application messages
#[derive(Debug, Clone)]
pub enum Message {
    // Playback controls
    Play,
    Pause,
    TogglePlayPause,
    Stop,
    SeekTo(f64),
    SeekRelative(f64),
    
    // Volume
    SetVolume(f32),
    ToggleMute,
    VolumeUp,
    VolumeDown,
    
    // File operations
    OpenFile,
    FileOpened(Option<PathBuf>),
    LoadFile(PathBuf),
    FileLoaded(Result<Duration, String>),
    
    // Playback updates
    PositionChanged(f64),
    DurationChanged(f64),
    PlaybackEnded,
    
    // UI
    ToggleFullscreen,
    ToggleControls,
    ToggleEqualizer,
    HideControls,
    
    // Equalizer
    SetEqPreset(EqualizerPreset),
    SetEqBand(usize, f32),
    
    // Subtitles
    CycleSubtitles,
    SetSubtitle(Option<usize>),
    SubtitlesLoaded(Vec<String>),
    
    // Playlist
    NextTrack,
    PreviousTrack,
    AddToPlaylist(PathBuf),
    
    // Window events
    WindowResized(u32, u32),
    KeyPressed(keyboard::Key),
    
    // Tick for UI updates
    Tick,
    
    // Error handling
    Error(String),
    ClearError,
}

impl NovPlayer {
    fn new(initial_file: Option<String>) -> (Self, Task<Message>) {
        let config = Config::load().unwrap_or_default();
        let player = PlayerEngine::new().expect("Failed to initialize player engine");
        
        let app = Self {
            player,
            state: PlayerState::Stopped,
            playlist: PlaylistManager::new(),
            config,
            volume: 1.0,
            muted: false,
            position: 0.0,
            duration: 0.0,
            fullscreen: false,
            show_controls: true,
            show_equalizer: false,
            eq_preset: EqualizerPreset::Flat,
            eq_bands: [0.0; 10],
            subtitle_tracks: Vec::new(),
            current_subtitle: None,
            error_message: None,
            video_handle: None,
            video_buffer: Vec::new(),
            width: 1280,
            height: 720,
        };

        // If a file was provided via command line, load it
        let task = if let Some(path) = initial_file {
            Task::perform(async move { PathBuf::from(path) }, Message::LoadFile)
        } else {
            Task::none()
        };

        (app, task)
    }

    fn title(&self) -> String {
        match &self.state {
            PlayerState::Playing(title) | PlayerState::Paused(title) => {
                format!("{} - NovPlayer", title)
            }
            _ => "NovPlayer".to_string(),
        }
    }

    fn theme(&self) -> Theme {
        NovTheme::dark()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Playback Controls
            Message::Play => {
                if let Err(e) = self.player.play() {
                    return Task::perform(async move { e.to_string() }, Message::Error);
                }
                if let PlayerState::Paused(title) = &self.state {
                    self.state = PlayerState::Playing(title.clone());
                }
            }
            Message::Pause => {
                if let Err(e) = self.player.pause() {
                    return Task::perform(async move { e.to_string() }, Message::Error);
                }
                if let PlayerState::Playing(title) = &self.state {
                    self.state = PlayerState::Paused(title.clone());
                }
            }
            Message::TogglePlayPause => {
                return match &self.state {
                    PlayerState::Playing(_) => self.update(Message::Pause),
                    PlayerState::Paused(_) => self.update(Message::Play),
                    PlayerState::Stopped => Task::none(),
                };
            }
            Message::Stop => {
                let _ = self.player.stop();
                self.state = PlayerState::Stopped;
                self.position = 0.0;
            }
            Message::SeekTo(pos) => {
                self.position = pos;
                let _ = self.player.seek_to(pos);
            }
            Message::SeekRelative(delta) => {
                let new_pos = (self.position + delta).max(0.0).min(self.duration);
                return self.update(Message::SeekTo(new_pos));
            }

            // Volume
            Message::SetVolume(vol) => {
                self.volume = vol.clamp(0.0, 1.0);
                if !self.muted {
                    let _ = self.player.set_volume(self.volume);
                }
            }
            Message::ToggleMute => {
                self.muted = !self.muted;
                let vol = if self.muted { 0.0 } else { self.volume };
                let _ = self.player.set_volume(vol);
            }
            Message::VolumeUp => {
                return self.update(Message::SetVolume(self.volume + 0.05));
            }
            Message::VolumeDown => {
                return self.update(Message::SetVolume(self.volume - 0.05));
            }

            // File Operations
            Message::OpenFile => {
                return Task::perform(
                    async {
                        let file = rfd::AsyncFileDialog::new()
                            .add_filter("Video Files", &["mkv", "mp4", "avi", "webm", "mov", "wmv", "flv"])
                            .add_filter("Audio Files", &["mp3", "flac", "wav", "ogg", "m4a", "aac"])
                            .add_filter("All Files", &["*"])
                            .pick_file()
                            .await;
                        file.map(|f| f.path().to_path_buf())
                    },
                    Message::FileOpened,
                );
            }
            Message::FileOpened(path) => {
                if let Some(p) = path {
                    return self.update(Message::LoadFile(p));
                }
            }
            Message::LoadFile(path) => {
                let path_str = path.to_string_lossy().to_string();
                let title = path.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Unknown".to_string());
                
                match self.player.load_file(&path_str) {
                    Ok(duration) => {
                        self.duration = duration.as_secs_f64();
                        self.position = 0.0;
                        self.state = PlayerState::Playing(title);
                        self.playlist.add(path.clone());
                        
                        // Load subtitle tracks
                        let tracks = self.player.get_subtitle_tracks();
                        self.subtitle_tracks = tracks;
                        self.current_subtitle = if self.subtitle_tracks.is_empty() {
                            None
                        } else {
                            Some(0)
                        };
                    }
                    Err(e) => {
                        return Task::perform(async move { e.to_string() }, Message::Error);
                    }
                }
            }
            Message::FileLoaded(result) => {
                match result {
                    Ok(duration) => {
                        self.duration = duration.as_secs_f64();
                    }
                    Err(e) => {
                        self.error_message = Some(e);
                    }
                }
            }

            // Playback Updates
            Message::PositionChanged(pos) => {
                self.position = pos;
            }
            Message::DurationChanged(dur) => {
                self.duration = dur;
            }
            Message::PlaybackEnded => {
                // Try to play next track
                if let Some(next) = self.playlist.next() {
                    return self.update(Message::LoadFile(next));
                } else {
                    self.state = PlayerState::Stopped;
                }
            }

            // UI
            Message::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                let mode = if self.fullscreen {
                    window::Mode::Fullscreen
                } else {
                    window::Mode::Windowed
                };
                return window::get_oldest().and_then(move |id| {
                    window::change_mode(id, mode)
                });
            }
            Message::ToggleControls => {
                self.show_controls = !self.show_controls;
            }
            Message::ToggleEqualizer => {
                self.show_equalizer = !self.show_equalizer;
            }
            Message::HideControls => {
                if matches!(self.state, PlayerState::Playing(_)) {
                    self.show_controls = false;
                }
            }

            // Equalizer
            Message::SetEqPreset(preset) => {
                self.eq_preset = preset;
                self.eq_bands = preset.get_bands();
                let _ = self.player.set_equalizer(&self.eq_bands);
            }
            Message::SetEqBand(index, value) => {
                if index < 10 {
                    self.eq_bands[index] = value.clamp(-12.0, 12.0);
                    self.eq_preset = EqualizerPreset::Custom;
                    let _ = self.player.set_equalizer(&self.eq_bands);
                }
            }

            // Subtitles
            Message::CycleSubtitles => {
                if self.subtitle_tracks.is_empty() {
                    self.current_subtitle = None;
                } else {
                    self.current_subtitle = match self.current_subtitle {
                        None => Some(0),
                        Some(i) if i + 1 < self.subtitle_tracks.len() => Some(i + 1),
                        Some(_) => None,
                    };
                    let _ = self.player.set_subtitle_track(self.current_subtitle);
                }
            }
            Message::SetSubtitle(track) => {
                self.current_subtitle = track;
                let _ = self.player.set_subtitle_track(track);
            }
            Message::SubtitlesLoaded(tracks) => {
                self.subtitle_tracks = tracks;
            }

            // Playlist
            Message::NextTrack => {
                if let Some(next) = self.playlist.next() {
                    return self.update(Message::LoadFile(next));
                }
            }
            Message::PreviousTrack => {
                if let Some(prev) = self.playlist.previous() {
                    return self.update(Message::LoadFile(prev));
                }
            }
            Message::AddToPlaylist(path) => {
                self.playlist.add(path);
            }

            // Window events
            Message::WindowResized(w, h) => {
                self.width = w;
                self.height = h;
                let _ = self.player.resize(w, h);
            }
            Message::KeyPressed(key) => {
                return self.handle_keyboard(key);
            }

            // Tick
            Message::Tick => {
                if matches!(self.state, PlayerState::Playing(_)) {
                    // Update position
                    if let Ok(pos) = self.player.get_position() {
                        self.position = pos;
                    }
                    // Update duration (polling for async load)
                    if let Ok(dur) = self.player.get_duration() {
                         if dur > 0.0 && self.duration == 0.0 {
                             self.duration = dur;
                         }
                    }
                    // Update playback status
                    if self.player.is_ended() {
                        return self.update(Message::PlaybackEnded);
                    }
                    
                    // Render video frame if needed
                    if self.player.update_video_needed() {
                        if let Some((w, h, data)) = self.player.render() {
                            // Create handle from frame data with correct dimensions
                            self.video_handle = Some(image::Handle::from_rgba(w, h, data));
                        }
                    }
                }
            }

            // Error handling
            Message::Error(msg) => {
                tracing::error!("Error: {}", msg);
                self.error_message = Some(msg);
            }
            Message::ClearError => {
                self.error_message = None;
            }
        }

        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        let tick = if matches!(self.state, PlayerState::Playing(_)) {
            iced::time::every(Duration::from_millis(16)).map(|_| Message::Tick)
        } else {
            Subscription::none()
        };

        let keyboard = keyboard::on_key_press(|key, _modifiers| {
            Some(Message::KeyPressed(key))
        });

        Subscription::batch([tick, keyboard])
    }

    fn view(&self) -> Element<Message> {
        let content = match &self.state {
            PlayerState::Stopped => self.view_welcome(),
            PlayerState::Playing(_) | PlayerState::Paused(_) => self.view_player(),
        };

        // Wrap in error overlay if needed
        let content = if let Some(error) = &self.error_message {
            column![
                content,
                self.view_error_banner(error),
            ].into()
        } else {
            content
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(container::dark)
            .into()
    }

    /// Handle keyboard input
    fn handle_keyboard(&mut self, key: keyboard::Key) -> Task<Message> {
        use keyboard::Key;
        use keyboard::key::Named;

        match key {
            Key::Named(Named::Space) => self.update(Message::TogglePlayPause),
            Key::Named(Named::ArrowLeft) => self.update(Message::SeekRelative(-5.0)),
            Key::Named(Named::ArrowRight) => self.update(Message::SeekRelative(5.0)),
            Key::Named(Named::ArrowUp) => self.update(Message::VolumeUp),
            Key::Named(Named::ArrowDown) => self.update(Message::VolumeDown),
            Key::Named(Named::Escape) => {
                if self.fullscreen {
                    self.update(Message::ToggleFullscreen)
                } else {
                    Task::none()
                }
            }
            Key::Character(c) => match c.as_str() {
                "f" | "F" => self.update(Message::ToggleFullscreen),
                "m" | "M" => self.update(Message::ToggleMute),
                "s" | "S" => self.update(Message::CycleSubtitles),
                "e" | "E" => self.update(Message::ToggleEqualizer),
                "o" | "O" => self.update(Message::OpenFile),
                "q" | "Q" => std::process::exit(0),
                _ => Task::none(),
            },
            _ => Task::none(),
        }
    }

    /// Welcome screen when no file is loaded
    fn view_welcome(&self) -> Element<Message> {
        let title = text("NovPlayer")
            .size(48)
            .style(|_theme: &Theme| text::Style {
                color: Some(Color::from_rgb(0.0, 0.66, 1.0)),
            });

        let subtitle = text("Drop a file or click to open")
            .size(18)
            .style(|_theme: &Theme| text::Style {
                color: Some(Color::from_rgb(0.6, 0.6, 0.6)),
            });

        let open_button = button(
            text("Open File").size(16)
        )
        .padding([12, 24])
        .on_press(Message::OpenFile);

        let shortcuts = text("Keyboard: O = Open, Space = Play/Pause, F = Fullscreen")
            .size(12)
            .style(|_theme: &Theme| text::Style {
                color: Some(Color::from_rgb(0.4, 0.4, 0.4)),
            });

        center(
            column![
                title,
                Space::with_height(10),
                subtitle,
                Space::with_height(30),
                open_button,
                Space::with_height(40),
                shortcuts,
            ]
            .align_x(iced::Alignment::Center)
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    /// Player view with video and controls
    fn view_player(&self) -> Element<Message> {
        let video_content: Element<Message> = if let Some(handle) = &self.video_handle {
             image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(iced::ContentFit::Contain)
                .into()
        } else {
             text("No Video").size(24).style(|_theme: &Theme| text::Style {
                color: Some(Color::from_rgb(0.3, 0.3, 0.3)),
            }).into()
        };

        let video_area = container(video_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|_theme: &Theme| container::Style {
            background: Some(Color::BLACK.into()),
             ..Default::default()
        });

        let controls = if self.show_controls {
            self.view_controls()
        } else {
            Space::with_height(0).into()
        };

        let equalizer = if self.show_equalizer {
            self.view_equalizer()
        } else {
            Space::with_height(0).into()
        };

        column![
            video_area,
            equalizer,
            controls,
        ]
        .into()
    }

    /// Control bar at the bottom
    fn view_controls(&self) -> Element<Message> {
        let is_playing = matches!(self.state, PlayerState::Playing(_));
        
        // Play/Pause button
        let play_pause = button(
            text(if is_playing { "||" } else { ">" }).size(20)
        )
        .padding([8, 16])
        .on_press(Message::TogglePlayPause);

        // Previous/Next buttons
        let prev = button(text("|<").size(16))
            .padding([8, 12])
            .on_press(Message::PreviousTrack);

        let next = button(text(">|").size(16))
            .padding([8, 12])
            .on_press(Message::NextTrack);

        // Time display
        let time_text = text(format!(
            "{} / {}",
            format_duration(self.position),
            format_duration(self.duration)
        ))
        .size(12)
        .style(|_theme: &Theme| text::Style {
            color: Some(Color::from_rgb(0.7, 0.7, 0.7)),
        });

        // Seek slider
        let seek_slider = slider(0.0..=self.duration.max(1.0), self.position, Message::SeekTo)
            .width(Length::Fill)
            .step(0.1);

        // Volume
        let volume_icon = button(
            text(if self.muted { "X" } else { "Vol" }).size(14)
        )
        .padding([8, 8])
        .on_press(Message::ToggleMute);

        let volume_slider = slider(0.0..=1.0, self.volume, Message::SetVolume)
            .width(80)
            .step(0.01);

        // Subtitle button
        let sub_text = if let Some(idx) = self.current_subtitle {
            format!("CC {}", idx + 1)
        } else {
            "CC".to_string()
        };
        let subtitle_btn = button(text(sub_text).size(12))
            .padding([6, 10])
            .on_press(Message::CycleSubtitles);

        // Equalizer button
        let eq_btn = button(text("EQ").size(12))
            .padding([6, 10])
            .on_press(Message::ToggleEqualizer);

        // Fullscreen button
        let fullscreen_btn = button(
            text(if self.fullscreen { "[-]" } else { "[+]" }).size(14)
        )
        .padding([8, 12])
        .on_press(Message::ToggleFullscreen);

        // Layout
        let timeline = row![
            time_text,
            seek_slider,
        ]
        .spacing(10)
        .align_y(iced::Alignment::Center);

        let main_controls = row![
            prev,
            play_pause,
            next,
            Space::with_width(20),
            volume_icon,
            volume_slider,
            Space::with_width(Length::Fill),
            subtitle_btn,
            eq_btn,
            fullscreen_btn,
        ]
        .spacing(5)
        .align_y(iced::Alignment::Center);

        container(
            column![
                timeline,
                main_controls,
            ]
            .spacing(8)
            .padding(12)
        )
        .style(|_theme: &Theme| container::Style {
            background: Some(Color::from_rgba(0.1, 0.1, 0.1, 0.95).into()),
            ..Default::default()
        })
        .width(Length::Fill)
        .into()
    }

    /// Equalizer panel
    fn view_equalizer(&self) -> Element<Message> {
        let frequencies = ["32", "64", "125", "250", "500", "1K", "2K", "4K", "8K", "16K"];
        
        let bands: Vec<Element<Message>> = frequencies
            .iter()
            .enumerate()
            .map(|(i, freq)| {
                let band_slider = slider(-12.0..=12.0, self.eq_bands[i], move |v| {
                    Message::SetEqBand(i, v)
                })
                .step(0.5)
                .width(40);

                column![
                    text(format!("{:.0}", self.eq_bands[i])).size(10),
                    band_slider,
                    text(*freq).size(10),
                ]
                .align_x(iced::Alignment::Center)
                .spacing(4)
                .into()
            })
            .collect();

        let presets = row![
            button(text("Flat").size(11)).padding([4, 8]).on_press(Message::SetEqPreset(EqualizerPreset::Flat)),
            button(text("Rock").size(11)).padding([4, 8]).on_press(Message::SetEqPreset(EqualizerPreset::Rock)),
            button(text("Pop").size(11)).padding([4, 8]).on_press(Message::SetEqPreset(EqualizerPreset::Pop)),
            button(text("Classical").size(11)).padding([4, 8]).on_press(Message::SetEqPreset(EqualizerPreset::Classical)),
            button(text("Bass Boost").size(11)).padding([4, 8]).on_press(Message::SetEqPreset(EqualizerPreset::BassBoost)),
        ]
        .spacing(8);

        container(
            column![
                row![
                    text("Equalizer").size(14),
                    Space::with_width(Length::Fill),
                    text(format!("Preset: {:?}", self.eq_preset)).size(12),
                ]
                .align_y(iced::Alignment::Center),
                Space::with_height(10),
                row(bands).spacing(15),
                Space::with_height(10),
                presets,
            ]
            .spacing(5)
            .padding(15)
        )
        .style(|_theme: &Theme| container::Style {
            background: Some(Color::from_rgba(0.08, 0.08, 0.08, 0.98).into()),
            ..Default::default()
        })
        .width(Length::Fill)
        .into()
    }

    /// Error banner
    fn view_error_banner(&self, error: &str) -> Element<Message> {
        container(
            row![
                text(format!("⚠ {}", error))
                    .size(14)
                    .style(|_theme: &Theme| text::Style {
                        color: Some(Color::from_rgb(1.0, 0.8, 0.0)),
                    }),
                Space::with_width(Length::Fill),
                button(text("✕").size(14))
                    .padding([4, 8])
                    .on_press(Message::ClearError),
            ]
            .align_y(iced::Alignment::Center)
            .padding(10)
        )
        .style(|_theme: &Theme| container::Style {
            background: Some(Color::from_rgba(0.3, 0.2, 0.0, 0.9).into()),
            ..Default::default()
        })
        .width(Length::Fill)
        .into()
    }
}

/// Format seconds to MM:SS or HH:MM:SS
fn format_duration(seconds: f64) -> String {
    let total_secs = seconds as u64;
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;

    if hours > 0 {
        format!("{:02}:{:02}:{:02}", hours, mins, secs)
    } else {
        format!("{:02}:{:02}", mins, secs)
    }
}

/// Run the application
pub fn run(initial_file: Option<String>) -> iced::Result {
    iced::application("NovPlayer", NovPlayer::update, NovPlayer::view)
        .subscription(NovPlayer::subscription)
        .theme(NovPlayer::theme)
        .window_size((1280.0, 720.0))
        .antialiasing(true)
        .run_with(move || NovPlayer::new(initial_file))
}
