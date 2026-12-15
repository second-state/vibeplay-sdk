//! Play in a window: 720×480, the same size as the handheld screen. A 240×160 frame is 3 times larger (nearest neighbor, on the CPU).
//! A 640×480 true-color frame is not scaled. It goes in the middle, with 40 black pixels on the left and on the right. The keyboard gives the keys, and the sound card plays the sound.

use crate::pick;
use crate::player::{Player, FPS};
use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use minifb::{Key, Window, WindowOptions};
use qfull::full::{key, Full, H, W};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// From keyboard keys to game keys.
const KEYS: [(Key, u32); 12] = [
    (Key::Up, key::UP),
    (Key::Down, key::DOWN),
    (Key::Left, key::LEFT),
    (Key::Right, key::RIGHT),
    (Key::X, key::A),
    (Key::Z, key::B),
    (Key::S, key::X),
    (Key::A, key::Y),
    (Key::Q, key::L1),
    (Key::W, key::R1),
    (Key::Enter, key::START),
    (Key::RightShift, key::SELECT),
];

pub fn play(name: &str, p: &mut Player) -> Result<()> {
    let (w, h) = (W * 3, H * 3);
    let mut win = Window::new(&format!("vibeplay · {name}"), w, h, WindowOptions::default()).map_err(|e| anyhow!(pick(format!("开不了窗口：{e}"), format!("Cannot open the window: {e}"))))?;
    // This loop keeps the frame rate itself. The window library must not sleep too.
    win.set_target_fps(0);
    let _sound = match audio(p.full().clone()) {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("{}", pick(format!("vibeplay：没有声音：{e:#}"), format!("vibeplay: no sound: {e:#}")));
            None
        }
    };
    let mut buf = vec![0u32; w * h];
    let period = Duration::from_secs_f64(1.0 / FPS as f64);
    let mut next = Instant::now();
    while win.is_open() && !win.is_key_down(Key::Escape) {
        let bits = KEYS.iter().filter(|(k, _)| win.is_key_down(*k)).fold(0, |acc, (_, b)| acc | b);
        if let Err(e) = p.step(bits) {
            p.full().synth(|s| s.stop());
            return Err(e);
        }
        p.last.blit(&mut buf, w, h);
        win.update_with_buffer(&buf, w, h).map_err(|e| anyhow!(pick(format!("画不了窗口：{e}"), format!("Cannot draw the window: {e}"))))?;
        next += period;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else {
            // If a frame is late, do not catch up: count again from now.
            next = now;
        }
    }
    p.full().synth(|s| s.stop());
    Ok(())
}

/// Open a sound output stream. When the sound card needs samples, mix them from the synthesizer.
fn audio(full: Arc<Full>) -> Result<cpal::Stream> {
    let dev = cpal::default_host().default_output_device().context(pick("没有声卡", "There is no sound device"))?;
    let cfg = dev.default_output_config().context(pick("声卡不给配置", "The sound device gives no configuration"))?;
    let channels = cfg.channels() as usize;
    full.synth(|s| s.set_rate(cfg.sample_rate().0));
    let mut mono = Vec::new();
    let err = |e| eprintln!("{}", pick(format!("vibeplay：声音出错：{e}"), format!("vibeplay: sound error: {e}")));
    let stream = match cfg.sample_format() {
        cpal::SampleFormat::F32 => dev.build_output_stream(
            &cfg.into(),
            move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                mono.resize(out.len() / channels, 0.0);
                full.synth(|s| s.render(&mut mono));
                for (frame, &x) in out.chunks_mut(channels).zip(&mono) {
                    frame.fill(x);
                }
            },
            err,
            None,
        )?,
        cpal::SampleFormat::I16 => dev.build_output_stream(
            &cfg.into(),
            move |out: &mut [i16], _: &cpal::OutputCallbackInfo| {
                mono.resize(out.len() / channels, 0.0);
                full.synth(|s| s.render(&mut mono));
                for (frame, &x) in out.chunks_mut(channels).zip(&mono) {
                    frame.fill((x * i16::MAX as f32) as i16);
                }
            },
            err,
            None,
        )?,
        f => return Err(anyhow!(pick(format!("不认识声卡的样本格式 {f:?}"), format!("Unknown sample format of the sound device: {f:?}")))),
    };
    stream.play()?;
    Ok(stream)
}
