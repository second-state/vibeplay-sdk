//! The command line itself: run shot, run --headless, pack, web and new with the template game (templates/blank).

use std::path::{Path, PathBuf};
use std::process::Command;

fn blank() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates/blank")
}

fn tmp(name: &str) -> PathBuf {
    let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("vibeplay-cli-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// Run one at a time: they all call cargo to build wasm.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The tests look for English text. Set the command line to English, whatever LANG is on the computer that runs the tests.
fn vibeplay(args: &[&str], cwd: &Path) -> Result<String, String> {
    vibeplay_in("en", args, cwd)
}

fn vibeplay_in(lang: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let out = Command::new(env!("CARGO_BIN_EXE_vibeplay"))
        .args(args)
        .current_dir(cwd)
        .env("CARGO_TARGET_DIR", Path::new(env!("CARGO_TARGET_TMPDIR")).join("vibeplay-wasm"))
        .env("VIBEPLAY_NO_UPDATE_CHECK", "1")
        .env("VIBEPLAY_LANG", lang)
        .output()
        .unwrap();
    if out.status.success() {
        Ok(String::from_utf8(out.stdout).unwrap())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

fn ok(args: &[&str], cwd: &Path) -> String {
    vibeplay(args, cwd).unwrap_or_else(|e| panic!("vibeplay {args:?} failed: {e}"))
}

#[test]
fn shot_saves_each_frame_and_crops() {
    let d = tmp("shot");
    let script = d.join("s.txt");
    std::fs::write(&script, "0 start\n").unwrap();
    let out = ok(&["shot", blank().to_str().unwrap(), "--frames", "60,10", "--input", script.to_str().unwrap(), "--out", "a.png", "--scale", "2"], &d);
    assert_eq!(out.lines().count(), 2, "{out}");
    for (n, (w, h)) in [(10, (480, 320)), (60, (480, 320))] {
        let r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(d.join(format!("a-{n}.png"))).unwrap())).read_info().unwrap();
        assert_eq!((r.info().width, r.info().height), (w, h));
    }
    ok(&["shot", blank().to_str().unwrap(), "--frames", "5", "--crop", "72,30,96,80", "--scale", "1", "--out", "c.png"], &d);
    let r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(d.join("c.png")).unwrap())).read_info().unwrap();
    assert_eq!((r.info().width, r.info().height), (96, 80));
    assert!(vibeplay(&["shot", blank().to_str().unwrap(), "--frames", "5", "--crop", "200,0,96,80"], &d).unwrap_err().contains("outside the screen"));
}

#[test]
fn headless_prints_the_tones_of_a_star() {
    let d = tmp("headless");
    let script = d.join("s.txt");
    // At the start, the player is at (112, 72) and the star is at (60, 40). Go up and left: they meet near frame 18.
    std::fs::write(&script, "0 start\n1-40 left up\n").unwrap();
    let out = ok(&["run", blank().to_str().unwrap(), "--headless", "--frames", "60", "--input", script.to_str().unwrap()], &d);
    assert!(out.contains("channel=1 hz=1320"), "catching a star makes a sound: {out}");
    assert!(out.contains("channel=2"), "the bass plays: {out}");
    assert!(out.ends_with("Ran 60 frames\n"));
}

#[test]
fn pack_holds_the_wasm_the_native_code_and_the_cover() {
    let d = tmp("pack");
    let out = ok(&["pack", blank().to_str().unwrap(), "--out", "o"], &d);
    assert!(out.contains("blank.vp"), "{out}");
    let f = std::fs::File::open(d.join("o/blank.vp")).unwrap();
    let mut a = tar::Archive::new(flate2::read::GzDecoder::new(f));
    let names: Vec<String> = a.entries().unwrap().map(|e| e.unwrap().path().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["app.toml", "bin/blank.wasm", "bin/blank.cwasm", "assets/cover.png"]);
    // Each pack gives the same bytes.
    ok(&["pack", blank().to_str().unwrap(), "--out", "p"], &d);
    assert_eq!(std::fs::read(d.join("o/blank.vp")).unwrap(), std::fs::read(d.join("p/blank.vp")).unwrap());
}

#[test]
fn web_is_one_file_with_the_game_inside() {
    let d = tmp("web");
    ok(&["web", blank().to_str().unwrap()], &d);
    let html = std::fs::read_to_string(d.join("dist/blank.html")).unwrap();
    assert!(html.contains("<title>Star Catch</title>"), "the English name is the default");
    assert!(html.contains("\"zh\":\"捡星星\""), "the Chinese name is there too");
    assert!(html.contains("vgLang") && html.contains("lang: () =>"), "the language can change, and the game can read it");
    assert!(html.contains("\"wasm\":\"AGFzbQ"), "the wasm is inside as base64");
    assert!(html.contains("cover.png"));
    assert!(!html.contains("{{"), "all placeholders in the template are filled");
    assert!(html.contains("classList.add(\"embed\")") && html.contains("vgKey"), "another page can embed it and send keys");
}

#[test]
fn new_writes_a_game_that_names_itself_after_the_folder() {
    let d = tmp("new");
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    ok(&["new", "star-catch", "--title", "Star Grab", "--sdk", sdk.to_str().unwrap()], &d);
    let g = d.join("star-catch");
    let m = std::fs::read_to_string(g.join("app.toml")).unwrap();
    assert!(m.contains("name      = \"star-catch\"") && m.contains("\"Star Grab\"") && m.contains("bin/star-catch.cwasm"), "{m}");
    let c = std::fs::read_to_string(g.join("Cargo.toml")).unwrap();
    assert!(c.contains("name = \"star-catch\"") && c.contains("vibeplay = { path = ") && c.contains("[workspace]"), "{c}");
    assert!(g.join("src/lib.rs").is_file() && g.join("assets/cover.png").is_file());
    assert!(vibeplay(&["new", "star-catch"], &d).unwrap_err().contains("is not empty"));
    assert!(vibeplay(&["new", "Star"], &d).unwrap_err().contains("lowercase"));
}

#[test]
fn typos_are_errors_not_ignored() {
    let d = tmp("typo");
    assert!(vibeplay(&["shot", ".", "--frame", "5"], &d).unwrap_err().contains("--frame"));
    assert!(vibeplay(&["fly"], &d).unwrap_err().contains("Unknown command"));
}

/// When the system language is not Chinese, the command line speaks English. When it is Chinese, it speaks Chinese.
#[test]
fn english_when_the_system_is_not_chinese() {
    let d = tmp("english");
    assert!(vibeplay_in("en", &["fly"], &d).unwrap_err().contains("Unknown command fly"));
    assert!(vibeplay_in("en_US.UTF-8", &["new", "Star"], &d).unwrap_err().contains("lowercase"));
    let help = vibeplay_in("en", &["help"], &d).unwrap();
    assert!(help.starts_with("vibeplay: make games"), "{help}");
    assert!(!help.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "the English help has no Chinese characters: {help}");
    assert!(vibeplay_in("zh_CN.UTF-8", &["help"], &d).unwrap().starts_with("vibeplay：做掌机游戏"));
}

/// Before it publishes, the command checks on this computer first. No login: it does not publish. No description in the manifest: it reports that before it uses the network.
#[test]
fn publish_checks_before_it_uploads() {
    let d = tmp("publish");
    let run = |args: &[&str], config: &Path| {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        Command::new(env!("CARGO_BIN_EXE_vibeplay")).args(args).current_dir(&d).env("XDG_CONFIG_HOME", config).env("VIBEPLAY_NO_UPDATE_CHECK", "1").env("VIBEPLAY_LANG", "en").env_remove("VIBEPLAY_MARKET").output().unwrap()
    };
    let none = d.join("no-config");
    let out = run(&["publish", blank().to_str().unwrap()], &none);
    assert!(String::from_utf8_lossy(&out.stderr).contains("You are not logged in"), "{}", String::from_utf8_lossy(&out.stderr));

    let cfg = d.join("config");
    std::fs::create_dir_all(cfg.join("vibeplay")).unwrap();
    // Nothing answers at this Market address. If the network came before the manifest check, the error would be about the connection, not the manifest.
    let market = "http://127.0.0.1:9";
    std::fs::write(cfg.join("vibeplay/market.json"), format!(r#"{{"market":"{market}","token":"vp_x","login":"t","agreed":true}}"#)).unwrap();
    let out = run(&["new", "mygame", "--sdk", Path::new(env!("CARGO_MANIFEST_DIR")).join("..").to_str().unwrap()], &cfg);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = run(&["publish", "mygame", "--market", market], &cfg);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("Add a description"), "{err}");
    assert!(!err.contains("Cannot connect"), "{err}");
}

/// When there is a new version, print one line on stderr after the command (after the error, if there is one). For one day, use the saved result without the network.
#[test]
fn tells_about_a_new_version() {
    let d = tmp("update");
    let cfg = d.join("config");
    std::fs::create_dir_all(cfg.join("vibeplay")).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let run = |latest: &str, off: bool| {
        std::fs::write(cfg.join("vibeplay/update.json"), format!(r#"{{"checked":{now},"latest":"{latest}"}}"#)).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_vibeplay"));
        c.arg("frob").current_dir(&d).env("XDG_CONFIG_HOME", &cfg).env("VIBEPLAY_LANG", "en").env_remove("CI").env_remove("VIBEPLAY_NO_UPDATE_CHECK");
        if off {
            c.env("VIBEPLAY_NO_UPDATE_CHECK", "1");
        }
        String::from_utf8_lossy(&c.output().unwrap().stderr).into_owned()
    };
    let err = run("99.0.0", false);
    assert!(err.contains("Unknown command frob"), "{err}");
    assert!(err.contains("vibeplay 99.0.0 is out") && err.contains("vibeplay update"), "{err}");
    assert!(err.find("Unknown").unwrap() < err.find("99.0.0").unwrap(), "the error comes first, then the hint: {err}");
    assert!(!run(env!("CARGO_PKG_VERSION"), false).contains("is out"), "no hint for the same version");
    assert!(!run("99.0.0", true).contains("is out"), "VIBEPLAY_NO_UPDATE_CHECK turns it off");
}
