//! Run the four games in examples/ with no window. Press keys from a script, then check the tones and the colors in the screenshots.
//! vibeplay builds the games to wasm itself, into the temporary directory of this test.

use std::path::{Path, PathBuf};
use std::process::Command;

fn app_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples").join(name)
}

fn tmp(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("vibeplay-examples-{}-{name}", std::process::id()))
}

/// Run one vibeplay at a time: they all call cargo to build wasm.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Run vibeplay once and return stdout. If it fails, the test fails and shows stderr.
fn vibeplay(app: &str, args: &[&str], script: &str) -> String {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let input = tmp(&format!("{app}-input.txt"));
    std::fs::write(&input, script).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vibeplay"))
        .args(args)
        .arg(app_dir(app))
        .arg("--input")
        .arg(&input)
        .env("CARGO_TARGET_DIR", Path::new(env!("CARGO_TARGET_TMPDIR")).join("vibeplay-wasm"))
        .env("VIBEPLAY_NO_UPDATE_CHECK", "1")
        .env("VIBEPLAY_LANG", "en")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&input);
    assert!(out.status.success(), "vibeplay {app} {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// Take a screenshot of frame `frames` (not scaled). Returns RGB, 240×160.
fn shot(app: &str, frames: u32, script: &str, extra: &[&str]) -> Vec<u8> {
    let png = tmp(&format!("{app}-{frames}.png"));
    let n = frames.to_string();
    let mut args = vec!["shot", "--frames", &n, "--scale", "1", "--out", png.to_str().unwrap()];
    args.extend_from_slice(extra);
    vibeplay(app, &args, script);
    let mut r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&png).unwrap())).read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    let _ = std::fs::remove_file(&png);
    assert_eq!((info.width, info.height), (240, 160));
    buf[..info.buffer_size()].to_vec()
}

fn px(rgb: &[u8], x: usize, y: usize) -> [u8; 3] {
    let i = (y * 240 + x) * 3;
    [rgb[i], rgb[i + 1], rgb[i + 2]]
}

fn count(rgb: &[u8], c: [u8; 3]) -> usize {
    rgb.as_chunks::<3>().0.iter().filter(|p| **p == c).count()
}

/// From the lines "frame N tone channel=… hz=…", the frame numbers of the lines that contain `has`.
fn tone_frames(out: &str, has: &str) -> Vec<u64> {
    out.lines().filter(|l| l.contains(" tone ") && l.contains(has)).filter_map(|l| l.split_whitespace().nth(1)?.parse().ok()).collect()
}

/// Courier: the cap of the courier.
const CAP: [u8; 3] = [0x24, 0x34, 0x7c];

#[test]
fn courier_runs_jumps_and_scrolls() {
    // Start at frame 5. The caption "1-1" stays for two seconds. Run right, then press A at frame 200 to jump.
    let script = "5 start\n140-399 right\n200-215 a\n";
    let out = vibeplay("courier", &["run", "--headless", "--frames", "400"], script);
    let jump: Vec<u64> = [392, 523, 784].iter().flat_map(|hz| tone_frames(&out, &format!("channel=1 hz={hz} ms=53"))).collect();
    assert_eq!(jump, [201, 202, 204], "the jump sound is three rising notes: {out}");
    assert!(tone_frames(&out, "channel=2").len() > 10, "the bass keeps playing: {out}");
    // The camera follows: the houses far away moved, and the courier is still on the screen.
    let a = shot("courier", 140, script, &[]);
    let b = shot("courier", 400, script, &[]);
    assert!(count(&b, CAP) > 10, "the courier is visible");
    let row = |rgb: &[u8]| (0..240).map(|x| px(rgb, x, 90)).collect::<Vec<_>>();
    assert_ne!(row(&a), row(&b), "the houses moved with the camera");
}

/// Thunder: the red headband of the first soldier.
const BAND: [u8; 3] = [0xe0, 0x28, 0x28];

#[test]
fn thunder_shoots_while_the_music_plays() {
    // After the caption, walk right and hold B to shoot.
    let script = "5 start\n170-260 right\n170-260 b\n";
    let out = vibeplay("thunder", &["run", "--headless", "--frames", "260"], script);
    let shots = tone_frames(&out, "channel=3 hz=2000");
    assert!(shots.len() >= 5, "holding B keeps shooting: {out}");
    assert_eq!(shots[0], 170, "the shot comes at once");
    assert_eq!(shots[1] - shots[0], 14, "the normal gun fires every 14 frames while B is down");
    // The gun and the music sound together: while the gun shoots, the melody and the bass also play.
    let (from, to) = (shots[0], shots[shots.len() - 1]);
    let during = |has: &str| tone_frames(&out, has).into_iter().filter(|n| (from..=to).contains(n)).count();
    assert!(during("channel=0") >= 3 && during("channel=2") >= 3, "{out}");
    // The hero blinks for the first second. Take the screenshot after that.
    let rgb = shot("thunder", 240, script, &[]);
    assert!(count(&rgb, BAND) > 4, "the headband is visible");
}

const SHOT: [u8; 3] = [0xff, 0xd2, 0x3f];

#[test]
fn skyfire_fires_volleys_after_the_banner() {
    // Press START on the title. The stage caption stays for two seconds. Then hold A to keep shooting.
    let script = "5 start\n130-250 a\n";
    let out = vibeplay("skyfire", &["run", "--headless", "--frames", "250"], script);
    let shots = tone_frames(&out, "channel=1 hz=1760");
    assert!(shots.len() >= 8, "holding A keeps shooting: {out}");
    assert!(shots[0] >= 130, "shooting starts only after the stage caption");
    assert!(!tone_frames(&out, "channel=0").is_empty(), "the stage music plays");
    // Take a screenshot: the bullets (yellow) fly up.
    let rgb = shot("skyfire", 200, script, &[]);
    assert!(count(&rgb, SHOT) > 20, "the bullets are visible");
}

#[test]
fn ironcamp_shoots_a_brick_and_draws_the_camp() {
    // Press START on the title, then A to select the stage. After the spawn light ends (frame 88), fire once: there is brick directly above tank 1.
    let script = "20 start\n40 a\n100 a\n";
    let out = vibeplay("ironcamp", &["run", "--headless", "--frames", "140"], script);
    assert_eq!(tone_frames(&out, "channel=1 hz=523"), [100], "the gun fires: {out}");
    assert_eq!(tone_frames(&out, "channel=3 hz=1800"), [100], "one strip of brick breaks: {out}");
    assert!(tone_frames(&out, "channel=0").len() >= 5, "the opening fanfare: {out}");
    let rgb = shot("ironcamp", 120, script, &[]);
    assert_eq!(px(&rgb, 56, 152), [0xa4, 0xd4, 0x68], "tank 1 is to the left of the camp");
    assert!(count(&rgb, [0xe8, 0xd4, 0x9c]) > 20, "the tent is visible");
    // The brick above tank 1 lost one strip (4 pixels) at the bottom.
    assert_eq!(px(&rgb, 56, 141), [0x12, 0x12, 0x1a]);
    assert_ne!(px(&rgb, 56, 137), [0x12, 0x12, 0x1a]);
}
