//! A sound of our own (plan 4.29): two short tones made here in code, no samples and no
//! files from anyone else. Panic: two notes going down. A confirmed press: one soft tick.
//! Off by default and played on this PC's speakers only (Settings › Effects): if OBS
//! captures the desktop sound it would reach the stream, so the person turns it on.

use std::f64::consts::PI;
use std::path::PathBuf;

const RATE: u32 = 22_050;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Panic,
    Press,
}

/// The notes of a tone: (frequency in Hz, length in ms), one after another.
fn notes(tone: Tone) -> &'static [(f64, u32)] {
    match tone {
        Tone::Panic => &[(880.0, 90), (587.33, 140)],
        Tone::Press => &[(1318.5, 28)],
    }
}

/// The tone as a WAV file: 16-bit mono PCM, each note faded in and out so it never clicks.
pub fn wav(tone: Tone) -> Vec<u8> {
    let mut samples: Vec<i16> = Vec::new();
    for &(hz, ms) in notes(tone) {
        let count = (RATE * ms / 1000) as usize;
        let fade = (RATE as usize * 6 / 1000).min(count / 2).max(1);
        for n in 0..count {
            let edge = n.min(count - 1 - n);
            let envelope = (edge as f64 / fade as f64).min(1.0);
            let wave = (2.0 * PI * hz * n as f64 / RATE as f64).sin();
            samples.push((wave * envelope * 0.35 * i16::MAX as f64) as i16);
        }
    }
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

/// The tone's file, written once to this PC's temporary folder.
pub fn file(tone: Tone) -> std::io::Result<PathBuf> {
    let name = match tone {
        Tone::Panic => "panic",
        Tone::Press => "press",
    };
    let path = std::env::temp_dir().join(format!("{}-tone-{name}.wav", crate::store::DATA_FOLDER));
    if !path.is_file() {
        std::fs::write(&path, wav(tone))?;
    }
    Ok(path)
}
