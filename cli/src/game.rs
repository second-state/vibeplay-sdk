//! The directory of a game: read the manifest, check it, build the game to wasm with cargo.

use crate::pick;
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// The fields of the manifest `app.toml` that the command line uses.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub app: AppSection,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppSection {
    pub name: String,
    /// The name. Used when there is no name for the system language.
    #[serde(default)]
    pub title: String,
    /// The Chinese name (optional).
    #[serde(default)]
    pub title_zh: String,
    /// The English name (optional).
    #[serde(default)]
    pub title_en: String,
    pub command: String,
    #[serde(default)]
    pub screen: String,
    /// The type of frame. Not set: 240×160, 256 colors. "640x480": true color (RGB565); the handheld does not scale it (QingOS ADR 0036).
    #[serde(default)]
    pub frame: String,
    #[serde(default)]
    pub rate_hz: u32,
    #[serde(default = "sixteen")]
    pub memory_mb: u64,
    #[serde(default)]
    pub cover: String,
    /// Game or app: `game` (the default) or `app`. The Market shows them in two sections.
    #[serde(default)]
    pub kind: String,
}

impl AppSection {
    /// The name in this language (`en`, `zh`).
    pub fn title_in(&self, lang: &str) -> &str {
        let t = if lang == "zh" { &self.title_zh } else { &self.title_en };
        [t, &self.title, &self.name].into_iter().find(|s| !s.is_empty()).unwrap()
    }
}

fn sixteen() -> u64 {
    16
}

/// A game: its directory and its manifest.
pub struct Game {
    pub dir: PathBuf,
    pub m: AppSection,
}

impl Game {
    /// Read the directory of a game. If the manifest is wrong, say where. The handheld does the same checks at install.
    pub fn open(dir: &Path) -> Result<Game> {
        let path = dir.join("app.toml");
        let text = std::fs::read_to_string(&path).with_context(|| pick(format!("{} 下没有 app.toml：这不是一个游戏的目录", dir.display()), format!("{} has no app.toml. It is not a game directory.", dir.display())))?;
        let m: Manifest = toml::from_str(&text).with_context(|| pick(format!("{} 写错了", path.display()), format!("{} has errors", path.display())))?;
        let a = m.app;
        let mut bad = Vec::new();
        if a.name.is_empty() || !a.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') || !a.name.starts_with(|c: char| c.is_ascii_lowercase()) {
            bad.push(pick(format!("name = \"{}\"：要英文小写开头，只用小写字母、数字、-", a.name), format!("name = \"{}\": start with a lowercase letter. Use only lowercase letters, digits and -.", a.name)));
        }
        if a.screen != "full" {
            bad.push(pick("要写 screen = \"full\"（整屏页）", "Write screen = \"full\" (full-screen page).").into());
        }
        if !a.frame.is_empty() && a.frame != "640x480" {
            bad.push(pick(format!("frame = \"{}\"：不写是 240×160，要真彩写 \"640x480\"", a.frame), format!("frame = \"{}\": if you do not write it, it is 240×160. For true color, write \"640x480\".", a.frame)));
        }
        if a.rate_hz != 60 {
            bad.push(pick(format!("rate_hz 是 {}，要 60", a.rate_hz), format!("rate_hz is {}. It must be 60.", a.rate_hz)));
        }
        if !a.command.ends_with(".cwasm") || !a.command.starts_with("bin/") {
            bad.push(pick(format!("command = \"{}\"：要 bin/<名字>.cwasm", a.command), format!("command = \"{}\": it must be bin/<name>.cwasm", a.command)));
        }
        if !a.kind.is_empty() && a.kind != "game" && a.kind != "app" {
            bad.push(pick(format!("kind = \"{}\"：游戏写 game（不写也是），应用写 app", a.kind), format!("kind = \"{}\": write game for a game (this is the default), or app for an app", a.kind)));
        }
        if !a.cover.is_empty() {
            let c = dir.join(&a.cover);
            if !a.cover.starts_with("assets/") || !a.cover.ends_with(".png") {
                bad.push(pick(format!("cover = \"{}\"：要 assets/ 下的一张 .png", a.cover), format!("cover = \"{}\": it must be a .png file in assets/", a.cover)));
            } else if !c.is_file() {
                bad.push(pick(format!("cover：没有 {}", c.display()), format!("cover: {} does not exist", c.display())));
            }
        }
        if !bad.is_empty() {
            bail!(pick(format!("{} 有几处不对：\n  - {}", path.display(), bad.join("\n  - ")), format!("{} has errors:\n  - {}", path.display(), bad.join("\n  - "))));
        }
        Ok(Game { dir: dir.to_path_buf(), m: a })
    }

    /// Build to wasm with cargo (release). Returns the path of the .wasm.
    pub fn build(&self) -> Result<PathBuf> {
        if !self.dir.join("Cargo.toml").is_file() {
            // No source: use the built file in bin/.
            let wasm = self.dir.join(&self.m.command).with_extension("wasm");
            return if wasm.is_file() { Ok(wasm) } else { bail!(pick(format!("{} 下没有 Cargo.toml，也没有编好的 {}", self.dir.display(), wasm.display()), format!("{} has no Cargo.toml and no built {}", self.dir.display(), wasm.display()))) };
        }
        build(&self.dir)
    }
}

/// Build a directory to wasm with cargo. Returns the path of the .wasm.
/// Every game is built for speed (opt-level 3), whatever its own Cargo.toml says: projects made before
/// SDK 0.4.4 have `opt-level = "z"`, and a frame then costs more than twice the CPU on the handheld.
pub fn build(dir: &Path) -> Result<PathBuf> {
    let out = std::process::Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["build", "--release", "--quiet", "--target", "wasm32-unknown-unknown", "--message-format=json-render-diagnostics"])
        .args(["--config", "profile.release.opt-level=3", "--manifest-path"])
        .arg(dir.join("Cargo.toml"))
        .stderr(std::process::Stdio::inherit())
        .output()
        .context(pick("起不来 cargo（vibeplay doctor 看看装好没有）", "Cannot start cargo. Run vibeplay doctor to check the installation."))?;
    if !out.status.success() {
        bail!(pick(format!("{} 编不过（错在上面）。缺 wasm32 目标就跑 vibeplay doctor", dir.display()), format!("Cannot build {} (the errors are above). If the wasm32 target is missing, run vibeplay doctor.", dir.display())));
    }
    let manifest = std::fs::canonicalize(dir.join("Cargo.toml"))?;
    let mut found = None;
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        // The path from cargo can contain symbolic links (on macOS, /var is /private/var). Resolve both sides, then compare.
        if v["reason"] != "compiler-artifact" || v["manifest_path"].as_str().and_then(|p| std::fs::canonicalize(p).ok()).as_deref() != Some(manifest.as_path()) {
            continue;
        }
        for f in v["filenames"].as_array().into_iter().flatten() {
            if let Some(f) = f.as_str().filter(|f| f.ends_with(".wasm")) {
                found = Some(PathBuf::from(f));
            }
        }
    }
    found.with_context(|| pick(format!("{} 编完了，没找到 .wasm（Cargo.toml 要有 crate-type = [\"cdylib\", \"rlib\"]）", dir.display()), format!("{} is built, but there is no .wasm file (Cargo.toml must have crate-type = [\"cdylib\", \"rlib\"])", dir.display())))
}

/// The command line gives a directory, or a .wasm or .cwasm file. Returns the module to run, the name and the memory limit.
pub fn module_of(path: &Path) -> Result<(PathBuf, String, u64)> {
    if path.is_file() {
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("game").to_string();
        return Ok((path.to_path_buf(), name, 64));
    }
    let g = Game::open(path)?;
    Ok((g.build()?, g.m.name.clone(), g.m.memory_mb))
}
