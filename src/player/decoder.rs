use ffmpeg_next as ffmpeg;
use ffmpeg_next::format::context::Input;
use ffmpeg_next::media::Type;
use ffmpeg_next::software::scaling::{context::Context as Scaler, flag::Flags};
use ffmpeg_next::util::frame::video::Video;
use ffmpeg_next::util::frame::audio::Audio;
use anyhow::{Result, anyhow};

pub struct VideoDecoder {
    decoder: ffmpeg::decoder::Video,
    scaler: Scaler,
    stream_index: usize,
    width: u32,
    height: u32,
}

impl VideoDecoder {
    pub fn new(input: &Input, width: u32, height: u32) -> Result<Self> {
        let stream = input
            .streams()
            .best(Type::Video)
            .ok_or_else(|| anyhow!("No video stream found"))?;
            
        let stream_index = stream.index();
        let context = ffmpeg::codec::context::Context::from_parameters(stream.parameters())?;
        let decoder = context.decoder().video()?;
        
        let scaler = Scaler::get(
            decoder.format(),
            decoder.width(),
            decoder.height(),
            ffmpeg::format::Pixel::RGBA,
            width,
            height,
            Flags::BILINEAR,
        )?;

        Ok(Self {
            decoder,
            scaler,
            stream_index,
            width,
            height,
        })
    }

    pub fn stream_index(&self) -> usize {
        self.stream_index
    }

    pub fn send_packet(&mut self, packet: &ffmpeg::Packet) -> Result<()> {
        self.decoder.send_packet(packet).map_err(|e| anyhow!(e))
    }

    pub fn receive_frame(&mut self, dest_frame: &mut Video) -> Result<()> {
        let mut decoded = Video::empty();
        self.decoder.receive_frame(&mut decoded).map_err(|e| anyhow!(e))?;
        
        // Scale/Convert frame
        self.scaler.run(&decoded, dest_frame).map_err(|e| anyhow!(e))?;
        
        // Preserve PTS from original frame (scaler doesn't copy it)
        dest_frame.set_pts(decoded.pts());
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        self.scaler = Scaler::get(
            self.decoder.format(),
            self.decoder.width(),
            self.decoder.height(),
            ffmpeg::format::Pixel::RGBA,
            width,
            height,
            Flags::BILINEAR,
        )?;
        self.width = width;
        self.height = height;
        Ok(())
    }
    
    pub fn flush(&mut self) {
        self.decoder.flush();
    }
}

pub struct AudioDecoder {
    decoder: ffmpeg::decoder::Audio,
    resampler: ffmpeg::software::resampling::Context,
    stream_index: usize,
    sample_rate: u32,
    channels: u16,
}

impl AudioDecoder {
    pub fn new(input: &Input) -> Result<Self> {
        let stream = input
            .streams()
            .best(Type::Audio)
            .ok_or_else(|| anyhow!("No audio stream found"))?;
            
        let stream_index = stream.index();
        let context = ffmpeg::codec::context::Context::from_parameters(stream.parameters())?;
        let decoder = context.decoder().audio()?;
        
        let sample_rate = decoder.rate();
        let channels = decoder.channels() as u16;
        
        // Resample to F32 Packed (interleaved) stereo at same sample rate
        let resampler = ffmpeg::software::resampling::Context::get(
            decoder.format(),
            decoder.channel_layout(),
            decoder.rate(),
            ffmpeg::format::Sample::F32(ffmpeg::format::sample::Type::Packed),
            ffmpeg::util::channel_layout::ChannelLayout::STEREO,
            sample_rate,
        )?;

        Ok(Self {
            decoder,
            resampler,
            stream_index,
            sample_rate,
            channels: 2, // Always output stereo
        })
    }

    pub fn stream_index(&self) -> usize {
        self.stream_index
    }
    
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    
    pub fn channels(&self) -> u16 {
        self.channels
    }
    
    pub fn send_packet(&mut self, packet: &ffmpeg::Packet) -> Result<()> {
        self.decoder.send_packet(packet).map_err(|e| anyhow!(e))
    }
    
    pub fn receive_frame(&mut self, dest: &mut Audio) -> Result<()> {
        self.decoder.receive_frame(dest).map_err(|e| anyhow!(e))
    }
    
    /// Resample audio frame and return f32 samples
    pub fn get_samples(&mut self, frame: &Audio) -> Result<Vec<f32>> {
        let mut resampled = Audio::empty();
        resampled.set_channel_layout(ffmpeg::util::channel_layout::ChannelLayout::STEREO);
        resampled.set_format(ffmpeg::format::Sample::F32(ffmpeg::format::sample::Type::Packed));
        resampled.set_rate(self.sample_rate);
        
        self.resampler.run(frame, &mut resampled).map_err(|e| anyhow!(e))?;
        
        // Extract samples from packed F32 data
        let data = resampled.data(0);
        let samples: &[f32] = unsafe {
            std::slice::from_raw_parts(data.as_ptr() as *const f32, data.len() / 4)
        };
        
        Ok(samples.to_vec())
    }
    
    pub fn flush(&mut self) {
        self.decoder.flush();
    }
}
