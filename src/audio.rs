use anyhow::{Context, Result};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct AudioEngine {
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
    sink: Sink,
    file_path: PathBuf,
    volume: f32,
    is_paused: bool,
}

impl AudioEngine {
    pub fn new() -> Result<Self> {
        let (stream, stream_handle) = OutputStream::try_default()
            .context("Failed to initialize default audio output stream (CoreAudio)")?;
        let sink = Sink::try_new(&stream_handle)
            .context("Failed to create audio sink")?;

        Ok(Self {
            _stream: stream,
            stream_handle,
            sink,
            file_path: PathBuf::new(),
            volume: 0.8,
            is_paused: false,
        })
    }

    pub fn load_and_play(&mut self, path: &Path) -> Result<()> {
        let file = File::open(path)
            .with_context(|| format!("Failed to open audio file: {}", path.display()))?;
        let decoder = Decoder::new(BufReader::new(file))
            .context("Failed to decode audio stream (format unsupported by symphonia)")?;

        let new_sink = Sink::try_new(&self.stream_handle)?;
        new_sink.set_volume(self.volume);
        new_sink.append(decoder);

        self.sink = new_sink;
        self.file_path = path.to_path_buf();
        self.is_paused = false;

        Ok(())
    }

    pub fn toggle_pause(&mut self) {
        if self.is_paused {
            self.sink.play();
            self.is_paused = false;
        } else {
            self.sink.pause();
            self.is_paused = true;
        }
    }

    pub fn is_paused(&self) -> bool {
        self.is_paused
    }

    #[allow(dead_code)]
    pub fn is_finished(&self) -> bool {
        self.sink.empty()
    }

    pub fn get_pos(&self) -> Duration {
        self.sink.get_pos()
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.5);
        self.sink.set_volume(self.volume);
    }

    pub fn adjust_volume(&mut self, delta: f32) {
        self.set_volume(self.volume + delta);
    }

    pub fn seek(&mut self, target: Duration) -> Result<()> {
        if self.file_path.as_os_str().is_empty() {
            return Ok(());
        }

        if self.sink.try_seek(target).is_ok() {
            return Ok(());
        }

        // Fallback: Recreate sink from file and seek
        let file = File::open(&self.file_path)?;
        let decoder = Decoder::new(BufReader::new(file))?;
        let new_sink = Sink::try_new(&self.stream_handle)?;
        new_sink.set_volume(self.volume);
        new_sink.append(decoder);
        let _ = new_sink.try_seek(target);

        if self.is_paused {
            new_sink.pause();
        }

        self.sink = new_sink;
        Ok(())
    }

    pub fn seek_relative(&mut self, delta_secs: i64, total_duration: Duration) {
        let current = self.get_pos();
        let current_secs = current.as_secs_f64();
        let new_secs = (current_secs + delta_secs as f64).max(0.0);
        let max_secs = total_duration.as_secs_f64();
        let target = Duration::from_secs_f64(if max_secs > 0.0 {
            new_secs.min(max_secs)
        } else {
            new_secs
        });

        let _ = self.seek(target);
    }

    pub fn replay(&mut self) -> Result<()> {
        self.seek(Duration::ZERO)
    }
}
