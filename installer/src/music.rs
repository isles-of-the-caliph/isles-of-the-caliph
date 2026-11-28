//! Optional, initially muted music. Audio-device work stays off the render thread.
use rodio::{buffer::SamplesBuffer, Decoder, OutputStream, OutputStreamBuilder, Sink, Source};
use std::{
    io::Cursor,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

const TRACK: &[u8] = include_bytes!("../assets/ember-tide.ogg");
// Ogg may decode a padded final block. The mastered loop endpoint is explicit
// so padding never adds a gap or changes the musical period.
const LOOP_FRAMES: usize = 2_194_286;
fn loop_source() -> Result<SamplesBuffer, String> {
    let decoder = Decoder::try_from(Cursor::new(TRACK)).map_err(|e| e.to_string())?;
    if decoder.channels() != 2 || decoder.sample_rate() != 48_000 {
        return Err("Unexpected music format".into());
    }
    let samples: Vec<f32> = decoder.take(LOOP_FRAMES * 2).collect();
    if samples.len() != LOOP_FRAMES * 2 {
        return Err("Music track is incomplete".into());
    }
    Ok(SamplesBuffer::new(2, 48_000, samples))
}
enum Command {
    Mute(bool),
    Reset,
}
struct Playback {
    sink: Sink,
    // The output stream must live at least as long as the sink.
    _stream: OutputStream,
}
impl Playback {
    fn open(errors: Sender<String>) -> Result<Self, String> {
        let source = loop_source()?;
        let mut stream = OutputStreamBuilder::from_default_device()
            .map_err(|e| e.to_string())?
            .with_error_callback(move |error| {
                let _ = errors.send(error.to_string());
            })
            .open_stream_or_fallback()
            .map_err(|e| e.to_string())?;
        stream.log_on_drop(false);
        let sink = Sink::connect_new(stream.mixer());
        sink.set_volume(0.30);
        // This buffered source wraps within the audio callback, without a
        // render-loop timer or reopening the decoder between repetitions.
        sink.append(source.repeat_infinite());
        Ok(Self {
            sink,
            _stream: stream,
        })
    }
}

pub struct Music {
    commands: Sender<Command>,
    errors: Receiver<String>,
    muted: bool,
}
impl Music {
    pub fn new() -> Self {
        let (commands, receiver) = mpsc::channel();
        let (errors, error_receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut playback: Option<Playback> = None;
            // No audio device is opened until the first explicit unmute.
            while let Ok(command) = receiver.recv() {
                match command {
                    Command::Reset => playback = None,
                    Command::Mute(true) => {
                        if let Some(player) = &playback {
                            player.sink.pause();
                        }
                    }
                    Command::Mute(false) => {
                        if let Some(player) = &playback {
                            player.sink.play();
                        } else {
                            match Playback::open(errors.clone()) {
                                Ok(player) => playback = Some(player),
                                Err(error) => {
                                    let _ = errors.send(error);
                                }
                            }
                        }
                    }
                }
            }
            // Dropping playback stops the stream when the GUI closes.
        });
        Self {
            commands,
            errors: error_receiver,
            muted: true,
        }
    }
    pub fn muted(&self) -> bool {
        self.muted
    }
    pub fn toggle(&mut self) {
        self.muted = !self.muted;
        let _ = self.commands.send(Command::Mute(self.muted));
    }
    pub fn error(&mut self) -> Option<String> {
        let error = self.errors.try_iter().last()?;
        self.muted = true;
        let _ = self.commands.send(Command::Reset);
        Some(format!(
            "Music unavailable: {error}. You can still patch the game."
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_muted_without_opening_an_audio_device() {
        let mut music = Music::new();
        assert!(music.muted());
        assert!(music.error().is_none());
    }

    #[test]
    fn embedded_track_repeats_sample_exactly_without_silence_or_extra_frames() {
        let decoder = loop_source().unwrap();
        assert_eq!(decoder.sample_rate(), 48_000);
        assert_eq!(decoder.channels(), 2);
        let samples: Vec<f32> = decoder.collect();
        assert_eq!(samples.len(), 2_194_286 * 2);
        assert!(samples
            .iter()
            .all(|sample| sample.is_finite() && sample.abs() < 1.));
        for second in samples.chunks(48_000 * 2) {
            let energy: f32 = second.iter().map(|s| s * s).sum::<f32>() / second.len() as f32;
            assert!(
                energy > 0.00001,
                "Unexpected silent section in decoded music"
            );
        }
        let mut repeated = loop_source().unwrap().repeat_infinite();
        for _ in 0..2 {
            for expected in &samples {
                assert_eq!(repeated.next(), Some(*expected));
            }
        }
        assert_eq!(repeated.next(), Some(samples[0]));
    }
}
