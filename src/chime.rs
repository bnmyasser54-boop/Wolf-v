// Rustamic (Dynamic Rust) — prayer reminder chime
// Copyright (C) 2026 AndrewNg (AndrewQng) <https://github.com/AndrewQng/DynamicRust>
// SPDX-License-Identifier: GPL-3.0-only

//! A short, calm notification chime for prayer reminders, synthesised in memory (no asset
//! files): two soft bell strikes a rising fifth apart (E5 → B5) with a light octave shimmer,
//! ~1.45 s, peaking around -10 dBFS so it is clearly audible but never loud.

const SAMPLE_RATE: u32 = 22_050;
const DURATION_SECS: f32 = 1.45;
/// Peak amplitude of the finished chime (0.30 of full scale ≈ -10 dBFS).
const PEAK: f32 = 0.30;

/// 16-bit mono PCM WAV of the prayer chime.
pub fn prayer_chime_wav() -> Vec<u8> {
    let total = (SAMPLE_RATE as f32 * DURATION_SECS) as usize;
    let mut samples = vec![0.0f32; total];

    // (start seconds, [(frequency Hz, weight)])
    let strikes: [(f32, [(f32, f32); 3]); 2] = [
        (0.00, [(659.25, 0.50), (987.77, 0.26), (1318.51, 0.10)]), // E5 + B5 + E6
        (0.26, [(987.77, 0.50), (1479.98, 0.24), (1975.53, 0.08)]), // B5 + F#6 + B6
    ];

    for (start, partials) in strikes {
        let first = (start * SAMPLE_RATE as f32) as usize;
        for (freq, weight) in partials {
            for (i, slot) in samples.iter_mut().enumerate().skip(first) {
                let local = i as f32 / SAMPLE_RATE as f32 - start;
                let attack = (local / 0.010).min(1.0);
                let decay = (-local * 4.2).exp();
                *slot += (std::f32::consts::TAU * freq * local).sin() * weight * attack * decay;
            }
        }
    }

    // Gentle peak, plus a 30 ms fade-out so the tail never clicks.
    let max = samples.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(0.001);
    let gain = PEAK / max;
    let fade = (SAMPLE_RATE as f32 * 0.03).max(1.0);
    for (i, slot) in samples.iter_mut().enumerate() {
        let remaining = total.saturating_sub(i) as f32;
        *slot *= gain * (remaining / fade).min(1.0);
    }

    let data_bytes = (total * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // Mono
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        let s = (sample * i16::MAX as f32).clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav
}

/// Plays the prayer chime asynchronously without blocking the UI thread.
#[cfg(target_os = "windows")]
pub fn play_prayer_chime() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static PLAYING: AtomicBool = AtomicBool::new(false);
    if PLAYING.swap(true, Ordering::AcqRel) {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("prayer-chime".to_string())
        .stack_size(256 * 1024)
        .spawn(|| {
            #[link(name = "winmm")]
            extern "system" {
                fn PlaySoundW(psz_sound: *const u8, hmod: *mut core::ffi::c_void, fdw_sound: u32) -> i32;
            }
            const SND_SYNC: u32 = 0x0000;
            const SND_MEMORY: u32 = 0x0004;
            const SND_NODEFAULT: u32 = 0x0002;
            let wav = prayer_chime_wav();
            unsafe {
                let _ = PlaySoundW(
                    wav.as_ptr(),
                    std::ptr::null_mut(),
                    SND_MEMORY | SND_SYNC | SND_NODEFAULT,
                );
            }
            PLAYING.store(false, Ordering::Release);
        });
}

/// Linux: hand the synthesised WAV to the first available system player.
#[cfg(target_os = "linux")]
pub fn play_prayer_chime() {
    let _ = std::thread::Builder::new()
        .name("prayer-chime".to_string())
        .stack_size(256 * 1024)
        .spawn(|| {
            let path = std::env::temp_dir().join("rustamic-prayer-chime.wav");
            if std::fs::write(&path, prayer_chime_wav()).is_err() {
                return;
            }
            for player in ["pw-play", "paplay", "aplay"] {
                let ok = std::process::Command::new(player)
                    .arg(&path)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                if ok {
                    break;
                }
            }
            let _ = std::fs::remove_file(&path);
        });
}

/// macOS: hand the synthesised WAV to `afplay`.
#[cfg(target_os = "macos")]
pub fn play_prayer_chime() {
    let _ = std::thread::Builder::new()
        .name("prayer-chime".to_string())
        .stack_size(256 * 1024)
        .spawn(|| {
            let path = std::env::temp_dir().join("rustamic-prayer-chime.wav");
            if std::fs::write(&path, prayer_chime_wav()).is_err() {
                return;
            }
            let _ = std::process::Command::new("afplay")
                .arg(&path)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            let _ = std::fs::remove_file(&path);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(samples: &[i16]) -> i32 {
        samples.iter().map(|s| (*s as i32).abs()).max().unwrap_or(0)
    }

    #[test]
    fn prayer_chime_is_a_valid_short_wav_with_a_gentle_peak() {
        let wav = prayer_chime_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        let data_len = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
        assert_eq!(data_len + 44, wav.len());

        let samples: Vec<i16> = wav[44..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect();
        let secs = samples.len() as f32 / SAMPLE_RATE as f32;
        assert!((1.0..=2.0).contains(&secs), "chime should be short, got {secs}s");

        // Audible but never loud: peak near -10 dBFS, and it really starts and ends quietly.
        let pk = peak(&samples);
        assert!(
            (7_000..=13_000).contains(&pk),
            "unexpected peak amplitude {pk}"
        );
        assert!(samples[0].abs() < 200, "must start from silence");
        assert!(samples[samples.len() - 1].abs() < 200, "must fade out");
    }
}
