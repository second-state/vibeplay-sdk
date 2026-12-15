//! Run a game: for each frame, give the keys, call `qing_tick` once, take the frame and the tones. Used with and without a window.
//! The loader and the screen and sound code come from qfull. The handheld uses the same code.

use crate::pick;
use crate::script::Script;
use anyhow::{Context, Result};
use qfull::full::{Frame, Full, Tone};
use std::path::Path;
use std::sync::Arc;

/// Frames per second of a full-screen app.
pub const FPS: u32 = 60;

pub struct Player {
    inner: qfull::Player,
    /// The number of frames that ran.
    pub frame_no: u64,
    /// The latest frame. If the game gave no new frame, it is still the previous one. With frame = "640x480" in the manifest, it is a 640×480 true-color frame.
    pub last: Frame,
}

impl Player {
    /// `data` is the save directory of the game (`data_write`). With None, the game cannot save.
    pub fn load(module: &Path, data: Option<std::path::PathBuf>, memory_mb: u64) -> Result<Player> {
        let inner = qfull::Player::load(module, data, memory_mb)?;
        let last = inner.full().blank();
        Ok(Player { inner, frame_no: 0, last })
    }

    /// Set the clock to `start` (Unix seconds) with a time zone offset of `tz` seconds. After that, it moves one second every 60 frames.
    pub fn set_clock(&mut self, start: i64, tz: i32) {
        self.inner.set_clock(start, tz);
    }

    pub fn full(&self) -> &Arc<Full> {
        self.inner.full()
    }

    /// Run one frame: give the keys of this frame, call `qing_tick`, take the frame. Returns the tones of this frame. Returns an error if the game fails (a panic or an endless loop).
    pub fn step(&mut self, buttons: u32) -> Result<Vec<Tone>> {
        self.inner.tick(buttons).with_context(|| pick(format!("第 {} 帧", self.frame_no), format!("Frame {}", self.frame_no)))?;
        let full = self.inner.full();
        if let Some(f) = full.take_frame() {
            self.last = f;
        }
        self.frame_no += 1;
        Ok(full.take_tones())
    }

    /// Run `frames` frames with no window, with keys from the script. The synthesizer also moves forward (it mixes the samples of each frame and drops them), so the tones have the correct length.
    pub fn run(&mut self, frames: u64, script: &Script, mut on_tone: impl FnMut(u64, &Tone)) -> Result<()> {
        let full = self.inner.full().clone();
        let mut buf = vec![0.0f32; (full.synth(|s| s.rate()) / FPS) as usize];
        for _ in 0..frames {
            let n = self.frame_no;
            for t in self.step(script.at(n))? {
                on_tone(n, &t);
            }
            full.synth(|s| s.render(&mut buf));
        }
        Ok(())
    }

    /// Save the latest frame as a PNG, `scale` times larger (nearest neighbor). `crop` keeps only one area: x, y, width, height, in pixels of the original size.
    pub fn shot(&self, out: &Path, scale: usize, crop: Option<(usize, usize, usize, usize)>) -> Result<()> {
        let k = scale.max(1);
        let (w, h) = self.last.size();
        let (x0, y0, cw, ch) = crop.unwrap_or((0, 0, w, h));
        if cw == 0 || ch == 0 || x0 + cw > w || y0 + ch > h {
            anyhow::bail!(pick(format!("--crop 出了画面：画面是 {w}×{h}"), format!("--crop is outside the screen. The screen is {w}×{h}.")));
        }
        let file = std::fs::File::create(out).with_context(|| pick(format!("写不了 {}", out.display()), format!("Cannot write {}", out.display())))?;
        let full = self.last.rgb_scaled(1);
        let mut rgb = Vec::with_capacity(cw * ch * 3 * k * k);
        for y in 0..ch * k {
            for x in 0..cw * k {
                let i = ((y0 + y / k) * w + x0 + x / k) * 3;
                rgb.extend_from_slice(&full[i..i + 3]);
            }
        }
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), (cw * k) as u32, (ch * k) as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgb)?;
        Ok(())
    }
}
