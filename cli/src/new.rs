//! `vibeplay new`: start a game from the template. `vibeplay skill`: the instructions for agents.
//! The template is templates/blank. It is built into the command line, so it works wherever the command line is installed.

use crate::pick;
use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

const LIB: &str = include_str!("../../templates/blank/src/lib.rs");
const MANIFEST: &str = include_str!("../../templates/blank/app.toml");
const COVER: &[u8] = include_bytes!("../../templates/blank/assets/cover.png");
/// The instructions for agents (the Skill). Claude Code and Codex install it as a skill. Other agents run `vibeplay skill` to read it.
pub const SKILL: &str = include_str!("../../skill/SKILL.md");

const REPO: &str = "https://github.com/second-state/vibeplay-sdk";

/// Start a game. `sdk` is a local vibeplay-sdk directory, for people who change the SDK. Usually the SDK comes from GitHub.
pub fn create(dir: &Path, title: Option<&str>, sdk: Option<&Path>) -> Result<()> {
    if dir.exists() && std::fs::read_dir(dir)?.next().is_some() {
        bail!(pick(format!("{} 已经有东西了：换一个新目录", dir.display()), format!("{} is not empty. Use a new directory.", dir.display())));
    }
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_lowercase()) || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        bail!(pick(format!("目录名「{name}」就是游戏的名字：要英文小写开头，只用小写字母、数字、-（比如 star-catch）"), format!("The directory name \"{name}\" is the game name. Start it with a lowercase letter. Use only lowercase letters, digits and - (for example star-catch).")));
    }
    let dep = match sdk {
        Some(p) => {
            let p = std::fs::canonicalize(p).with_context(|| pick(format!("没有 {}", p.display()), format!("{} does not exist", p.display())))?;
            if !p.join("vibeplay/Cargo.toml").is_file() {
                bail!(pick(format!("{} 不是 vibeplay-sdk 的目录", p.display()), format!("{} is not a vibeplay-sdk directory", p.display())));
            }
            format!("vibeplay = {{ path = \"{}\" }}", p.join("vibeplay").display())
        }
        None => format!("vibeplay = {{ git = \"{REPO}\", tag = \"v{}\" }}", env!("CARGO_PKG_VERSION")),
    };
    let title = title.unwrap_or(&name);
    let cargo = format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
{dep}

# The game is its own workspace, so it does not mix with another Rust project around it.
[workspace]

# The wasm build uses release. Optimized for speed: a frame costs less CPU, so the handheld uses less battery.
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
panic = "abort"
"#
    );
    let manifest = MANIFEST.replace("\"blank\"", &format!("\"{name}\"")).replace("bin/blank.cwasm", &format!("bin/{name}.cwasm"));
    // A new game has only one name (the default is the directory name). Keep the Chinese name as a comment line, to turn on when needed.
    let manifest: String = manifest
        .lines()
        .map(|l| {
            if l.starts_with("title_zh") {
                "# title_zh  = \"Chinese name\"          # used when the system language is Chinese\n".to_string()
            } else if l.starts_with("description_zh") {
                "# description_zh = \"Chinese description\"\n".to_string()
            } else if l.starts_with("description ") {
                "description    = \"\"   # one or two sentences for the Market: write them before you publish\n".to_string()
            } else if l.starts_with("title ") {
                format!("title     = \"{}\"\n", title.replace('"', ""))
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    // Put the new name on the title screen too. If not, the first run shows "STAR CATCH" from the template.
    let shown = format!("{:?}", title.to_uppercase());
    let lib = LIB.replace("\"STAR CATCH\"", &shown).replace("\"捡星星\"", &shown);
    let files: [(&str, &[u8]); 5] = [
        ("Cargo.toml", cargo.as_bytes()),
        ("app.toml", manifest.as_bytes()),
        ("src/lib.rs", lib.as_bytes()),
        ("assets/cover.png", COVER),
        (".gitignore", b"/target\n/bin\n/dist\n/save\n*.png\n!/assets/*.png\n"),
    ];
    for (rel, bytes) in files {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(&p, bytes).with_context(|| pick(format!("写不了 {}", p.display()), format!("Cannot write {}", p.display())))?;
    }
    println!("{}", pick(format!("起好了：{}", dir.display()), format!("Created: {}", dir.display())));
    println!("{}", pick(format!("  cd {} && vibeplay run        开窗口玩", dir.display()), format!("  cd {} && vibeplay run        play in a window", dir.display())));
    println!("{}", pick("  规则在 src/lib.rs 的 step，画面在 draw。给 agent 看的说明：vibeplay skill", "  The rules are in step in src/lib.rs. The drawing is in draw. Instructions for an agent: vibeplay skill"));
    Ok(())
}

/// Install the instructions as a skill for Claude Code and Codex. If `to` is given, install only into that directory (for example .claude/skills in a project).
pub fn install_skill(to: Option<&Path>) -> Result<()> {
    let dirs: Vec<PathBuf> = match to {
        Some(d) => vec![d.to_path_buf()],
        None => {
            let home = PathBuf::from(std::env::var_os("HOME").context(pick("没有 HOME", "HOME is not set"))?);
            let mut v: Vec<PathBuf> = [".claude", ".codex"].iter().map(|a| home.join(a)).filter(|p| p.is_dir()).map(|p| p.join("skills")).collect();
            if v.is_empty() {
                v.push(home.join(".claude/skills"));
            }
            v
        }
    };
    for d in dirs {
        let p = d.join("vibeplay/SKILL.md");
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(&p, SKILL).with_context(|| pick(format!("写不了 {}", p.display()), format!("Cannot write {}", p.display())))?;
        println!("{}", p.display());
    }
    println!("{}", pick("Claude Code、Codex 开着的话，重开一下才读得到。", "If Claude Code or Codex is open, start it again to load the Skill."));
    println!("{}", pick("别的 agent：让它先跑 vibeplay skill 读说明。", "Other agents: tell the agent to run vibeplay skill first to read the instructions."));
    Ok(())
}
