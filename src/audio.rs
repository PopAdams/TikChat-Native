//! A single short notification at a time. Never change the Windows mixer.
use crate::options::Options;
use std::{
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};
use windows::{Win32::Media::Audio::*, core::PSTR};
pub fn devices() -> Vec<String> {
    unsafe {
        (0..waveOutGetNumDevs())
            .map(|i| {
                let mut caps = WAVEOUTCAPSW::default();
                if waveOutGetDevCapsW(i as usize, &mut caps, size_of::<WAVEOUTCAPSW>() as u32) != 0
                {
                    return format!("Output {}", i + 1);
                }
                let name = caps.szPname;
                String::from_utf16_lossy(&name)
                    .trim_end_matches('\0')
                    .to_string()
            })
            .collect()
    }
}
fn samples(i: usize, path: &str, vol: i32) -> Option<(Vec<i16>, u32, u16)> {
    let gain = vol as f32 / 100.;
    if path.is_empty() {
        let len = [3300, 5100, 2700, 4600][i];
        let hz = [800., 1080., 630., 360.][i];
        let data = (0..len)
            .map(|n| {
                let s = n as f32 / len as f32;
                let wave =
                    (std::f32::consts::TAU * hz * (n as f32 / 24000.) * (1. + s * 0.08)).sin();
                (wave * gain * 14000. * (1. - s).powi(2) * (s * 40.).min(1.)) as i16
            })
            .collect();
        return Some((data, 24000, 1));
    }
    let mut wav = hound::WavReader::open(path).ok()?;
    let spec = wav.spec();
    if !(1..=2).contains(&spec.channels)
        || spec.bits_per_sample != 16
        || spec.sample_format != hound::SampleFormat::Int
        || !(8000..=96000).contains(&spec.sample_rate)
        || wav.len() == 0
        || wav.duration() > spec.sample_rate * 3
    {
        return None;
    }
    let data = wav
        .samples::<i16>()
        .map(|s| s.map(|v| (v as f32 * gain) as i16))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    Some((data, spec.sample_rate, spec.channels))
}
pub type Playback = Receiver<Result<(), &'static str>>;
pub fn play(o: &Options, i: usize) -> Playback {
    let output = o.output.clone();
    let path = o.wav[i].clone();
    let volume = o.volume;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = (|| {
            let (mut pcm, rate, ch) =
                samples(i, &path, volume).ok_or("Cek WAV 16 bit, maksimal 3 detik")?;
            let id = if output.is_empty() {
                u32::MAX
            } else {
                devices()
                    .iter()
                    .position(|d| *d == output)
                    .ok_or("Output suara tidak tersambung")? as u32
            };
            let fmt = WAVEFORMATEX {
                wFormatTag: 1,
                nChannels: ch,
                nSamplesPerSec: rate,
                nAvgBytesPerSec: rate * ch as u32 * 2,
                nBlockAlign: ch * 2,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut h = HWAVEOUT::default();
            let mut header = WAVEHDR {
                lpData: PSTR(pcm.as_mut_ptr().cast()),
                dwBufferLength: (pcm.len() * 2) as u32,
                ..Default::default()
            };
            let size = size_of::<WAVEHDR>() as u32;
            unsafe {
                if waveOutOpen(Some(&mut h), id, &fmt, None, None, MIDI_WAVE_OPEN_TYPE(0)) != 0 {
                    return Err("Output suara tidak tersedia");
                }
                let mut ok = false;
                if waveOutPrepareHeader(h, &mut header, size) == 0 {
                    ok = waveOutWrite(h, &mut header, size) == 0;
                    // Keep both header and samples alive until the driver releases the buffer.
                    let start = std::time::Instant::now();
                    while waveOutUnprepareHeader(h, &mut header, size) == 33 {
                        if start.elapsed() > Duration::from_secs(4) {
                            waveOutReset(h);
                            ok = false;
                        }
                        thread::sleep(Duration::from_millis(20));
                    }
                }
                waveOutClose(h);
                if !ok {
                    return Err("Gagal memutar notifikasi");
                }
            }
            Ok(())
        })();
        let _ = tx.send(result);
    });
    rx
}
#[test]
fn clip_bounds() {
    for i in 0..4 {
        let (pcm, rate, _) = samples(i, "", 50).unwrap();
        assert!(pcm.len() < rate as usize / 4 && pcm.iter().any(|&s| s != 0));
        assert!(samples(i, "", 0).unwrap().0.iter().all(|&v| v == 0));
    }
    assert!(samples(0, "missing.wav", 10).is_none());
}
#[test]
fn wav_import() {
    let name = std::env::temp_dir().join(format!("tikchat-alert-{}.wav", std::process::id()));
    let mut wav = hound::WavWriter::create(
        &name,
        hound::WavSpec {
            channels: 1,
            sample_rate: 24000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    for s in [1200i16, -500, 0] {
        wav.write_sample(s).unwrap()
    }
    wav.finalize().unwrap();
    let (pcm, rate, channels) = samples(0, name.to_str().unwrap(), 50).unwrap();
    std::fs::remove_file(&name).unwrap();
    assert_eq!(pcm, [600, -250, 0]);
    assert_eq!((rate, channels), (24000, 1));
    let outputs = devices();
    assert!(outputs.iter().all(|s| !s.is_empty()));
}
