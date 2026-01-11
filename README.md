# NovPlayer

A modern, cross-platform media player built in Rust, inspired by KMPlayer's sleek UI.

![NovPlayer](assets/screenshot.png)

## Features

- 🎬 **Universal Format Support** - MKV, MP4, WebM, AVI, and more via libmpv
- 🎥 **4K UHD & HDR** - Hardware-accelerated playback for high-resolution content
- 📝 **Subtitles** - SRT, ASS/SSA, VTT, and embedded subtitle support
- 🎵 **Audio Equalizer** - 10-band EQ with presets (Rock, Pop, Classical, Bass Boost)
- 📋 **Playlist Management** - Create, save, and manage playlists
- 🌙 **Modern Dark Theme** - Beautiful, eye-friendly interface
- ⌨️ **Keyboard Shortcuts** - Full keyboard navigation support

## Supported Formats

| Video Codecs | Audio Codecs | Containers |
|--------------|--------------|------------|
| H.264 (x264) | AAC | MKV |
| H.265 (x265) | MP3 | MP4 |
| VP9 | FLAC | WebM |
| AV1 | Opus | AVI |

## Installation

### Prerequisites

**Linux (Ubuntu/Debian):**
```bash
sudo apt install libmpv-dev libgtk-3-dev
```

**Linux (Fedora):**
```bash
sudo dnf install mpv-libs-devel gtk3-devel
```

**Linux (Arch):**
```bash
sudo pacman -S mpv gtk3
```

**macOS:**
```bash
brew install mpv
```

**Windows:**
Download mpv from [mpv.io](https://mpv.io/installation/) and add to PATH.

### Build from Source

```bash
git clone https://github.com/novplayer/novplayer.git
cd novplayer
cargo build --release
```

The binary will be at `target/release/novplayer`.

## Usage

```bash
# Launch player
novplayer

# Open a file directly
novplayer /path/to/video.mkv
```

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `Space` | Play/Pause |
| `←` / `→` | Seek -5s / +5s |
| `↑` / `↓` | Volume +5% / -5% |
| `F` | Toggle Fullscreen |
| `M` | Mute |
| `S` | Cycle Subtitles |
| `E` | Toggle Equalizer |
| `O` | Open File |
| `Esc` | Exit Fullscreen |
| `Q` | Quit |

## License

MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

- [mpv](https://mpv.io/) - The powerful media player that powers our playback engine
- [iced](https://iced.rs/) - Cross-platform GUI library for Rust
- [KMPlayer](https://www.kmplayer.com/) - UI inspiration
