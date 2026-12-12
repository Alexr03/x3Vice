//! Authentic x3Vice / frontend sound engine (`HUD_FRONTEND_DEFAULT_SOUNDSET`,
//! `HintCamSounds`, `Phone_SoundSet_Default`).
//!
//! Uses a lightweight pure-Win32 `winmm.dll` (`waveOut`) polyphonic stereo mixer
//! at 44.1 kHz (zero external crate dependencies, zero audio clipping during fast
//! scrolling, sleeps with 0% CPU when idle).
//!
//! Automatically loads optional user-supplied PCM `.wav` overrides from
//! `<x3viceStuff>/Sounds/{focus_in,nav_up_down,nav_left_right,select,back,text_arrive,error}.wav`
//! and falls back cleanly to a studio-tuned synthesized target engine UI sound bank.
//!
//! x3Vice design & soundset cues inspired by MAFINS's MenyooSP (GPL-3.0).

use std::f32::consts::TAU;
use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

/// All seven frontend cues used by original x3Vice (`Menu.cpp` & `Game.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum MenuSound {
    /// `HintCamSounds` / `"FocusIn"` — menu opened (F8 / RB+Left).
    FocusIn = 0,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"NAV_UP_DOWN"` — scroll up/down.
    NavUpDown = 1,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"NAV_LEFT_RIGHT"` — slider/texter step.
    NavLeftRight = 2,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"SELECT"` — confirm / toggle.
    Select = 3,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"BACK"` — submenu back / menu close.
    Back = 4,
    /// `Phone_SoundSet_Default` / `"Text_Arrive_Tone"` — bottom-left feed toast.
    TextArrive = 5,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"ERROR"` — invalid/locked feedback.
    Error = 6,
}

impl MenuSound {
    pub const COUNT: usize = 7;

    pub const fn file_stem(self) -> &'static str {
        match self {
            Self::FocusIn => "focus_in",
            Self::NavUpDown => "nav_up_down",
            Self::NavLeftRight => "nav_left_right",
            Self::Select => "select",
            Self::Back => "back",
            Self::TextArrive => "text_arrive",
            Self::Error => "error",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::FocusIn => "FocusIn (Menu Open)",
            Self::NavUpDown => "NAV_UP_DOWN (Scroll)",
            Self::NavLeftRight => "NAV_LEFT_RIGHT (Adjust)",
            Self::Select => "SELECT (Confirm)",
            Self::Back => "BACK (Cancel / Close)",
            Self::TextArrive => "Text_Arrive_Tone (Toast)",
            Self::Error => "ERROR (Denied)",
        }
    }
}

const SAMPLE_RATE: u32 = 44_100;
const CHANNELS: u16 = 2;
const CHUNK_FRAMES: usize = 512; // ~11.6 ms low-latency stereo slice
const NUM_BUFFERS: usize = 4;
const MAX_VOICES: usize = 8;
/// Close the WinMM `waveOut` handle cleanly after 20 seconds of complete silence so idle gameplay
/// carries zero active WinMM/MMCSS audio session overhead (reopens seamlessly on the next chime).
const IDLE_CLOSE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);
/// Subtle 0.72 ms fade-in ramp applied on the first chunk after a fresh `waveOutOpen` so even
/// custom user `.wav` files with a non-zero initial sample never click or pop on lazy reopen.
const REOPEN_FADE_FRAMES: usize = 32;

static SOUND_ENABLED: AtomicBool = AtomicBool::new(true);
/// Master volume scaled 0..=100.
static SOUND_VOLUME: AtomicU32 = AtomicU32::new(75);
/// True strictly while a live WinMM `HWAVEOUT` handle is open on the mixer thread.
static AUDIO_DEVICE_OPEN: AtomicBool = AtomicBool::new(false);

pub fn is_device_open() -> bool {
    AUDIO_DEVICE_OPEN.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    SOUND_ENABLED.store(on, Ordering::Relaxed);
    if !on
        && AUDIO_DEVICE_OPEN.load(Ordering::Relaxed)
        && let Some(engine) = ENGINE.get()
    {
        // Lock `queue` briefly before notifying so `mixer_thread` cannot miss the wake between
        // reading `SOUND_ENABLED` and entering `wait_timeout(IDLE_CLOSE_TIMEOUT)`.
        let _guard = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
        engine.wake.notify_one();
    }
}

pub fn is_enabled() -> bool {
    SOUND_ENABLED.load(Ordering::Relaxed)
}

pub fn set_volume(percent: u32) {
    let clamped = percent.min(100);
    SOUND_VOLUME.store(clamped, Ordering::Relaxed);
    if clamped == 0
        && AUDIO_DEVICE_OPEN.load(Ordering::Relaxed)
        && let Some(engine) = ENGINE.get()
    {
        let _guard = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
        engine.wake.notify_one();
    }
}

pub fn volume() -> u32 {
    SOUND_VOLUME.load(Ordering::Relaxed)
}

/// Triggers a x3Vice frontend cue asynchronously on the polyphonic mixer.
pub fn play(sound: MenuSound) {
    // The tests drive the menu, and each run played its chimes out loud.
    if cfg!(test) || !SOUND_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let vol = SOUND_VOLUME.load(Ordering::Relaxed);
    if vol == 0 {
        return;
    }
    let gain = (vol as f32 / 100.0).clamp(0.0, 1.0);
    let engine = ENGINE.get_or_init(AudioEngine::start);
    engine.trigger(sound, gain);
}

/// Reloads custom `.wav` overrides from `<sounds_dir>` (e.g. `x3viceStuff/Sounds/`).
pub fn load_custom_bank(sounds_dir: &Path) {
    let engine = ENGINE.get_or_init(AudioEngine::start);
    let mut bank = engine.bank.lock().unwrap_or_else(|e| e.into_inner());
    let mut loaded = 0usize;
    for (idx, cue) in [
        MenuSound::FocusIn,
        MenuSound::NavUpDown,
        MenuSound::NavLeftRight,
        MenuSound::Select,
        MenuSound::Back,
        MenuSound::TextArrive,
        MenuSound::Error,
    ]
    .into_iter()
    .enumerate()
    {
        let path = sounds_dir.join(format!("{}.wav", cue.file_stem()));
        if let Ok(bytes) = std::fs::read(&path)
            && let Some(pcm) = decode_wav_stereo_f32(&bytes)
        {
            bank[idx] = pcm;
            loaded += 1;
        }
    }
    if loaded > 0 {
        tracing::info!(
            dir = %sounds_dir.display(),
            count = loaded,
            "x3Vice loaded custom WAV frontend sound overrides"
        );
    }
}

struct Voice {
    cue: usize,
    pos: usize,
    gain: f32,
}

struct MixerQueue {
    voices: Vec<Voice>,
}

struct AudioEngine {
    bank: Mutex<[Vec<[f32; 2]>; MenuSound::COUNT]>,
    queue: Mutex<MixerQueue>,
    wake: Condvar,
}

static ENGINE: OnceLock<&'static AudioEngine> = OnceLock::new();

impl AudioEngine {
    fn start() -> &'static AudioEngine {
        let bank = [
            synth_focus_in(),
            synth_nav_up_down(),
            synth_nav_left_right(),
            synth_select(),
            synth_back(),
            synth_text_arrive(),
            synth_error(),
        ];
        let engine: &'static AudioEngine = Box::leak(Box::new(AudioEngine {
            bank: Mutex::new(bank),
            queue: Mutex::new(MixerQueue {
                voices: Vec::with_capacity(MAX_VOICES),
            }),
            wake: Condvar::new(),
        }));
        let _ = std::thread::Builder::new()
            .name("x3vice-audio".into())
            .spawn(move || mixer_thread(engine));
        engine
    }

    fn trigger(&self, sound: MenuSound, gain: f32) {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        if q.voices.len() >= MAX_VOICES {
            q.voices.remove(0);
        }
        q.voices.push(Voice {
            cue: sound as usize,
            pos: 0,
            gain,
        });
        self.wake.notify_one();
    }
}

// ---------------------------------------------------------------------------
// x3Vice menu sounds (44.1 kHz stereo)
//
// A menu that is open for hours is heard thousands of times, so every cue is a short, soft,
// pure tone: no noise bursts, no high pings, and scrolling is the quietest of all.
// ---------------------------------------------------------------------------

/// One sine partial of a cue: glides from `from` Hz to `to` Hz, at relative level `amp`,
/// starting `delay` seconds in.
struct Partial {
    from: f32,
    to: f32,
    amp: f32,
    delay: f32,
}

const fn note(hz: f32, amp: f32) -> Partial {
    Partial { from: hz, to: hz, amp, delay: 0.0 }
}

/// Sums the partials under a 3 ms attack and an exponential decay that reaches silence at
/// `secs`, scaled so the loudest sample is `peak`.
fn tone(secs: f32, peak: f32, partials: &[Partial]) -> Vec<[f32; 2]> {
    let n = (SAMPLE_RATE as f32 * secs) as usize;
    let mut phases = vec![0.0f32; partials.len()];
    let mut out: Vec<f32> = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mut s = 0.0;
        for (p, phase) in partials.iter().zip(&mut phases) {
            let pt = t - p.delay;
            if pt < 0.0 {
                continue;
            }
            let len = secs - p.delay;
            let hz = p.from + (p.to - p.from) * (pt / len);
            *phase += TAU * hz / SAMPLE_RATE as f32;
            // attack, then a decay that is 60 dB down at the end, then a short fade to exact zero
            let env = (pt / 0.003).min(1.0) * (-6.9 * pt / len).exp() * ((len - pt) / 0.004).min(1.0);
            s += phase.sin() * p.amp * env;
        }
        out.push(s);
    }
    let loudest = out.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    out.into_iter().map(|s| [s * peak / loudest; 2]).collect()
}

/// Menu opened: two soft rising notes.
fn synth_focus_in() -> Vec<[f32; 2]> {
    tone(0.16, 0.14, &[note(392.0, 1.0), Partial { from: 587.0, to: 587.0, amp: 0.9, delay: 0.05 }])
}

/// Scroll up/down: the cue heard most, so the shortest and quietest.
fn synth_nav_up_down() -> Vec<[f32; 2]> {
    tone(0.022, 0.07, &[note(520.0, 1.0)])
}

/// Slider step: the scroll tick, a little higher.
fn synth_nav_left_right() -> Vec<[f32; 2]> {
    tone(0.022, 0.07, &[note(660.0, 1.0)])
}

/// Confirm / toggle: a soft two-partial pop.
fn synth_select() -> Vec<[f32; 2]> {
    tone(0.06, 0.13, &[note(700.0, 1.0), note(1050.0, 0.35)])
}

/// Back / close: a short falling note.
fn synth_back() -> Vec<[f32; 2]> {
    tone(0.07, 0.11, &[Partial { from: 470.0, to: 330.0, amp: 1.0, delay: 0.0 }])
}

/// Notification: a quiet bell. Most toggles raise one, right after their own cue.
fn synth_text_arrive() -> Vec<[f32; 2]> {
    tone(0.14, 0.06, &[note(880.0, 1.0), note(1320.0, 0.25)])
}

/// Invalid / locked: two low notes.
fn synth_error() -> Vec<[f32; 2]> {
    tone(0.16, 0.14, &[note(220.0, 1.0), Partial { from: 196.0, to: 196.0, amp: 1.0, delay: 0.08 }])
}

// ---------------------------------------------------------------------------
// Minimal PCM WAV decoder for optional custom `x3viceStuff/Sounds/*.wav`
// ---------------------------------------------------------------------------

fn decode_wav_stereo_f32(bytes: &[u8]) -> Option<Vec<[f32; 2]>> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut audio_fmt = 0u16;
    let mut data: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        pos += 8;
        if pos + size > bytes.len() {
            break;
        }
        let chunk = &bytes[pos..pos + size];
        if id == b"fmt " && chunk.len() >= 16 {
            audio_fmt = u16::from_le_bytes([chunk[0], chunk[1]]);
            channels = u16::from_le_bytes([chunk[2], chunk[3]]);
            sample_rate = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
            bits_per_sample = u16::from_le_bytes([chunk[14], chunk[15]]);
        } else if id == b"data" {
            data = Some(chunk);
        }
        pos += size + (size & 1);
    }

    let raw = data?;
    if sample_rate == 0 || (channels != 1 && channels != 2) {
        return None;
    }
    let ch = channels as usize;
    let frames: Vec<[f32; 2]> = match (audio_fmt, bits_per_sample) {
        (1, 16) => {
            let step = ch * 2;
            raw.chunks_exact(step)
                .map(|f| {
                    let l = i16::from_le_bytes([f[0], f[1]]) as f32 / 32768.0;
                    let r = if ch == 2 {
                        i16::from_le_bytes([f[2], f[3]]) as f32 / 32768.0
                    } else {
                        l
                    };
                    [l, r]
                })
                .collect()
        }
        (1, 8) => raw
            .chunks_exact(ch)
            .map(|f| {
                let l = (f[0] as f32 - 128.0) / 128.0;
                let r = if ch == 2 { (f[1] as f32 - 128.0) / 128.0 } else { l };
                [l, r]
            })
            .collect(),
        (3, 32) => {
            let step = ch * 4;
            raw.chunks_exact(step)
                .map(|f| {
                    let l = f32::from_le_bytes([f[0], f[1], f[2], f[3]]).clamp(-1.0, 1.0);
                    let r = if ch == 2 {
                        f32::from_le_bytes([f[4], f[5], f[6], f[7]]).clamp(-1.0, 1.0)
                    } else {
                        l
                    };
                    [l, r]
                })
                .collect()
        }
        _ => return None,
    };

    if frames.is_empty() {
        return None;
    }
    if sample_rate == SAMPLE_RATE {
        return Some(frames);
    }
    // Linear resample to 44.1 kHz.
    let ratio = sample_rate as f64 / SAMPLE_RATE as f64;
    let out_len = ((frames.len() as f64) / ratio).round().max(1.0) as usize;
    let mut resampled = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = i as f64 * ratio;
        let idx = (src as usize).min(frames.len() - 1);
        let next = (idx + 1).min(frames.len() - 1);
        let frac = (src - idx as f64) as f32;
        let l = frames[idx][0] + (frames[next][0] - frames[idx][0]) * frac;
        let r = frames[idx][1] + (frames[next][1] - frames[idx][1]) * frac;
        resampled.push([l, r]);
    }
    Some(resampled)
}

// ---------------------------------------------------------------------------
// Pure Win32 `winmm.dll` waveOut polyphonic output thread
// ---------------------------------------------------------------------------

type HWAVEOUT = *mut c_void;
const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
const WAVE_FORMAT_PCM: u16 = 1;
const WHDR_DONE: u32 = 0x0000_0001;

#[repr(C)]
struct WaveFormatEx {
    format_tag: u16,
    channels: u16,
    samples_per_sec: u32,
    avg_bytes_per_sec: u32,
    block_align: u16,
    bits_per_sample: u16,
    cb_size: u16,
}

#[repr(C)]
struct WaveHdr {
    lp_data: *mut i16,
    dw_buffer_length: u32,
    dw_bytes_recorded: u32,
    dw_user: usize,
    dw_flags: u32,
    dw_loops: u32,
    lp_next: *mut WaveHdr,
    reserved: usize,
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn waveOutOpen(
        phwo: *mut HWAVEOUT,
        device_id: u32,
        pwfx: *const WaveFormatEx,
        callback: usize,
        instance: usize,
        fdw_open: u32,
    ) -> u32;
    fn waveOutPrepareHeader(hwo: HWAVEOUT, pwh: *mut WaveHdr, cbwh: u32) -> u32;
    fn waveOutWrite(hwo: HWAVEOUT, pwh: *mut WaveHdr, cbwh: u32) -> u32;
    fn waveOutUnprepareHeader(hwo: HWAVEOUT, pwh: *mut WaveHdr, cbwh: u32) -> u32;
    fn waveOutReset(hwo: HWAVEOUT) -> u32;
    fn waveOutClose(hwo: HWAVEOUT) -> u32;
}

#[inline]
fn apply_reopen_fade_in(mix: &mut [[f32; 2]; CHUNK_FRAMES]) {
    let n = REOPEN_FADE_FRAMES.min(CHUNK_FRAMES);
    for (i, frame) in mix.iter_mut().take(n).enumerate() {
        let gain = (i as f32 + 1.0) / (n as f32);
        frame[0] *= gain;
        frame[1] *= gain;
    }
}

fn close_wave_out_clean(
    handle: &mut HWAVEOUT,
    headers: &mut [Box<WaveHdr>],
    prepared: &mut [bool; NUM_BUFFERS],
) {
    if handle.is_null() {
        return;
    }
    // Tail-silence chunks (~23 ms of pure zeros) were already queued after the last active voice;
    // wait briefly for every prepared buffer to finish playback (`WHDR_DONE`) so `waveOutClose`
    // is 100% click/pop-free without cutting off any decaying envelope.
    let mut all_done = true;
    for _ in 0..24 {
        all_done = headers
            .iter()
            .enumerate()
            .all(|(i, h)| !prepared[i] || (h.dw_flags & WHDR_DONE) != 0);
        if all_done {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    // SAFETY: valid open `HWAVEOUT` handle owned exclusively by this mixer thread.
    unsafe {
        if !all_done {
            let _ = waveOutReset(*handle);
        }
        for (i, hdr) in headers.iter_mut().enumerate() {
            if prepared[i] {
                let _ = waveOutUnprepareHeader(*handle, &mut **hdr, size_of::<WaveHdr>() as u32);
                prepared[i] = false;
            }
            hdr.dw_flags = WHDR_DONE;
        }
        let _ = waveOutClose(*handle);
    }
    *handle = std::ptr::null_mut();
    AUDIO_DEVICE_OPEN.store(false, Ordering::Release);
}

fn mixer_thread(engine: &'static AudioEngine) {
    let wfx = WaveFormatEx {
        format_tag: WAVE_FORMAT_PCM,
        channels: CHANNELS,
        samples_per_sec: SAMPLE_RATE,
        avg_bytes_per_sec: SAMPLE_RATE * u32::from(CHANNELS) * 2,
        block_align: CHANNELS * 2,
        bits_per_sample: 16,
        cb_size: 0,
    };

    // Lazy device open: keep `handle == null` until the first chime actually fires (zero audio
    // session overhead on boot & after `IDLE_CLOSE_TIMEOUT` of silence!).
    let mut handle: HWAVEOUT = std::ptr::null_mut();
    let mut open_warned = false;

    let mut pcm_bufs: Vec<Box<[i16; CHUNK_FRAMES * 2]>> = (0..NUM_BUFFERS)
        .map(|_| Box::new([0i16; CHUNK_FRAMES * 2]))
        .collect();
    let mut headers: Vec<Box<WaveHdr>> = pcm_bufs
        .iter_mut()
        .map(|buf| {
            Box::new(WaveHdr {
                lp_data: buf.as_mut_ptr(),
                dw_buffer_length: (CHUNK_FRAMES * 2 * size_of::<i16>()) as u32,
                dw_bytes_recorded: 0,
                dw_user: 0,
                dw_flags: WHDR_DONE,
                dw_loops: 0,
                lp_next: std::ptr::null_mut(),
                reserved: 0,
            })
        })
        .collect();
    let mut prepared = [false; NUM_BUFFERS];

    let mut next_slot = 0usize;
    let mut tail_silence = 0u8;
    let mut fresh_open = false;

    loop {
        // Sleep with 0% CPU when idle; if `waveOut` is open, release it cleanly after 20s idle.
        {
            let mut q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
            while q.voices.is_empty() && tail_silence == 0 {
                if handle.is_null() {
                    q = engine.wake.wait(q).unwrap_or_else(|e| e.into_inner());
                } else if !SOUND_ENABLED.load(Ordering::Relaxed)
                    || SOUND_VOLUME.load(Ordering::Relaxed) == 0
                {
                    // Sound disabled or muted: close `HWAVEOUT` immediately instead of waiting 20s!
                    drop(q);
                    close_wave_out_clean(&mut handle, &mut headers, &mut prepared);
                    next_slot = 0;
                    fresh_open = false;
                    q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
                } else {
                    let (next_q, wait_res) = engine
                        .wake
                        .wait_timeout(q, IDLE_CLOSE_TIMEOUT)
                        .unwrap_or_else(|e| e.into_inner());
                    q = next_q;
                    let muted = !SOUND_ENABLED.load(Ordering::Relaxed)
                        || SOUND_VOLUME.load(Ordering::Relaxed) == 0;
                    if (wait_res.timed_out() || muted) && q.voices.is_empty() && tail_silence == 0 {
                        drop(q);
                        close_wave_out_clean(&mut handle, &mut headers, &mut prepared);
                        next_slot = 0;
                        fresh_open = false;
                        q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
                    }
                }
            }
        }

        // Lazily open `waveOut` on demand (and recover cleanly if an audio device connects later).
        if handle.is_null() {
            // SAFETY: standard `waveOutOpen` with valid PCM format descriptor.
            let res = unsafe { waveOutOpen(&mut handle, WAVE_MAPPER, &wfx, 0, 0, 0) };
            if res != 0 || handle.is_null() {
                handle = std::ptr::null_mut();
                if !open_warned {
                    open_warned = true;
                    tracing::warn!(
                        code = res,
                        "x3Vice audio: waveOutOpen unavailable (silent mode until audio device available)"
                    );
                }
                let mut q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
                q.voices.clear();
                tail_silence = 0;
                continue;
            }
            open_warned = false;
            AUDIO_DEVICE_OPEN.store(true, Ordering::Release);
            next_slot = 0;
            fresh_open = true;
        }

        // Wait briefly for the ring slot to finish playback before refilling.
        let hdr = &mut *headers[next_slot];
        while prepared[next_slot] && (hdr.dw_flags & WHDR_DONE) == 0 {
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        if prepared[next_slot] {
            // SAFETY: header finished playing (`WHDR_DONE`).
            unsafe {
                let _ = waveOutUnprepareHeader(handle, hdr, size_of::<WaveHdr>() as u32);
            }
            prepared[next_slot] = false;
        }

        // Mix active polyphonic voices into this stereo chunk.
        let mut mix = [[0.0f32; 2]; CHUNK_FRAMES];
        let active_any = {
            let bank = engine.bank.lock().unwrap_or_else(|e| e.into_inner());
            let mut q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
            for voice in &mut q.voices {
                let clip = &bank[voice.cue];
                let avail = clip.len().saturating_sub(voice.pos).min(CHUNK_FRAMES);
                for i in 0..avail {
                    let s = clip[voice.pos + i];
                    mix[i][0] += s[0] * voice.gain;
                    mix[i][1] += s[1] * voice.gain;
                }
                voice.pos += avail;
            }
            q.voices.retain(|v| v.pos < bank[v.cue].len());
            !q.voices.is_empty()
        };

        if fresh_open {
            apply_reopen_fade_in(&mut mix);
            fresh_open = false;
        }

        if active_any {
            tail_silence = 2;
        } else {
            tail_silence = tail_silence.saturating_sub(1);
        }

        let buf = &mut *pcm_bufs[next_slot];
        for i in 0..CHUNK_FRAMES {
            // Soft-limit polyphonic peaks so rapid scrolling never clips harshly.
            let l = (mix[i][0].tanh() * 32767.0) as i16;
            let r = (mix[i][1].tanh() * 32767.0) as i16;
            buf[i * 2] = l;
            buf[i * 2 + 1] = r;
        }

        hdr.dw_flags = 0;
        // SAFETY: valid device handle, pinned boxed buffer & header.
        unsafe {
            if waveOutPrepareHeader(handle, hdr, size_of::<WaveHdr>() as u32) == 0 {
                prepared[next_slot] = true;
                let _ = waveOutWrite(handle, hdr, size_of::<WaveHdr>() as u32);
            }
        }
        next_slot = (next_slot + 1) % NUM_BUFFERS;
    }

    #[allow(unreachable_code)]
    close_wave_out_clean(&mut handle, &mut headers, &mut prepared);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_synthesized_cues_are_nonempty_and_bounded() {
        let clips = [
            synth_focus_in(),
            synth_nav_up_down(),
            synth_nav_left_right(),
            synth_select(),
            synth_back(),
            synth_text_arrive(),
            synth_error(),
        ];
        for (i, clip) in clips.iter().enumerate() {
            assert!(!clip.is_empty(), "clip {i} empty");
            let peak = clip
                .iter()
                .flat_map(|s| s.iter())
                .fold(0.0f32, |m, &v| m.max(v.abs()));
            assert!(peak > 0.05 && peak <= 1.0, "clip {i} peak out of range: {peak}");
        }
    }

    #[test]
    fn reopen_fade_in_ramps_smoothly_and_preserves_steady_body() {
        let mut mix = [[0.8f32, -0.6f32]; CHUNK_FRAMES];
        apply_reopen_fade_in(&mut mix);
        assert!(mix[0][0].abs() < 0.05 && mix[0][1].abs() < 0.05, "sample 0 starts near zero");
        assert!(mix[REOPEN_FADE_FRAMES / 2][0] > mix[0][0], "ramp increases monotonically");
        assert!((mix[REOPEN_FADE_FRAMES - 1][0] - 0.8).abs() < 1e-6);
        assert!((mix[REOPEN_FADE_FRAMES][0] - 0.8).abs() < 1e-6);
        assert!((mix[CHUNK_FRAMES - 1][1] + 0.6).abs() < 1e-6);
    }

    #[test]
    fn close_wave_out_clean_is_noop_on_null_handle() {
        let mut handle: HWAVEOUT = std::ptr::null_mut();
        let mut headers: Vec<Box<WaveHdr>> = Vec::new();
        let mut prepared = [false; NUM_BUFFERS];
        close_wave_out_clean(&mut handle, &mut headers, &mut prepared);
        assert!(handle.is_null());
        assert_eq!(prepared, [false; NUM_BUFFERS]);
        assert!(IDLE_CLOSE_TIMEOUT >= std::time::Duration::from_secs(10));
        assert!((1..CHUNK_FRAMES).contains(&REOPEN_FADE_FRAMES));
    }
}
