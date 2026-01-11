use ffmpeg_next as ffmpeg;
use ffmpeg_next::format::context::Input;
use ffmpeg_next::media::Type;
use ffmpeg_next::software::scaling::{context::Context as Scaler, flag::Flags};
use ffmpeg_next::util::frame::video::Video;
use std::path::Path;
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
        let mut context = ffmpeg::codec::context::Context::from_parameters(stream.parameters())?;
        let mut decoder = context.decoder().video()?;
        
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
}

pub struct AudioDecoder {
    decoder: ffmpeg::decoder::Audio,
    resampler: ffmpeg::software::resampling::Context,
    stream_index: usize,
}

impl AudioDecoder {
    pub fn new(input: &Input) -> Result<Self> {
        let stream = input
            .streams()
            .best(Type::Audio)
            .ok_or_else(|| anyhow!("No audio stream found"))?;
            
        let stream_index = stream.index();
        let mut context = ffmpeg::codec::context::Context::from_parameters(stream.parameters())?;
        let mut decoder = context.decoder().audio()?;
        
        let resampler = ffmpeg::software::resampling::Context::get(
            decoder.format(),
            decoder.channel_layout(),
            decoder.rate(),
            ffmpeg::format::Sample::F32(ffmpeg::format::sample::Type::Planar),
            decoder.channel_layout(),
            decoder.rate(),
        )?;

        Ok(Self {
            decoder,
            resampler,
            stream_index,
        })
    }

    pub fn stream_index(&self) -> usize {
        self.stream_index
    }
    
    pub fn send_packet(&mut self, packet: &ffmpeg::Packet) -> Result<()> {
        self.decoder.send_packet(packet).map_err(|e| anyhow!(e))
    }
    
    pub fn decoder(&mut self) -> &mut ffmpeg::decoder::Audio {
        &mut self.decoder
    }
    
    pub fn resampler(&mut self) -> &mut ffmpeg::software::resampling::Context {
        &mut self.resampler
    }
}
