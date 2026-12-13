//! 一个游戏的目录：读清单、查清单、用 cargo 编成 wasm。

use crate::pick;
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// 清单 `app.toml` 里命令行用得到的几项。
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub app: AppSection,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppSection {
    pub name: String,
    /// 名字。系统是哪种语言、又没有那种语言的名字时用它。
    #[serde(default)]
    pub title: String,
    /// 中文的名字（可以不写）。
    #[serde(default)]
    pub title_zh: String,
    /// 英文的名字（可以不写）。
    #[serde(default)]
    pub title_en: String,
    pub command: String,
    #[serde(default)]
    pub screen: String,
    /// 交哪种画面：不写是 240×160、256 色；"640x480" 是真彩（RGB565），掌机不放大（QingOS 的 ADR 0036）。
    #[serde(default)]
    pub frame: String,
    #[serde(default)]
    pub rate_hz: u32,
    #[serde(default = "sixteen")]
    pub memory_mb: u64,
    #[serde(default)]
    pub cover: String,
    /// 游戏还是应用：`game`（不写就是）或 `app`。集市按它分两栏。
    #[serde(default)]
    pub kind: String,
    /// 收作品：作品文件的扩展名，比如 `pack`。不写就不收（`vibeplay::works()` 一直是空的）。
    #[serde(default)]
    pub works: String,
}

/// 一个作品文件最大多少字节。网页版存在 localStorage 里，不能太大。
pub const WORK_MAX: usize = 256 * 1024;

/// 作品的文件名对不对：要清单写的扩展名，能当存档的名字（没有 `/`，不以 `.` 开头），不太长。
pub fn work_name_ok(name: &str, ext: &str) -> bool {
    let stem = name.strip_suffix(&format!(".{ext}")).unwrap_or("");
    !stem.is_empty() && name.len() <= 64 && !name.starts_with('.') && !name.contains('/') && !name.contains('\\') && !name.contains("..") && !name.chars().any(char::is_control)
}

impl AppSection {
    /// 这种语言（`en`、`zh`）下的名字。
    pub fn title_in(&self, lang: &str) -> &str {
        let t = if lang == "zh" { &self.title_zh } else { &self.title_en };
        [t, &self.title, &self.name].into_iter().find(|s| !s.is_empty()).unwrap()
    }
}

fn sixteen() -> u64 {
    16
}

/// 一个游戏：目录和清单。
pub struct Game {
    pub dir: PathBuf,
    pub m: AppSection,
}

impl Game {
    /// 读一个游戏的目录。清单不对就说哪里不对：掌机装的时候也会这样查。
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
        if !a.works.is_empty() && (a.works.len() > 8 || !a.works.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) || ["vp", "wasm", "cwasm", "toml"].contains(&a.works.as_str())) {
            bad.push(pick(format!("works = \"{}\"：写作品文件的扩展名，小写字母和数字，最多 8 个，比如 \"pack\"", a.works), format!("works = \"{}\": write the file extension of works, lowercase letters and digits, at most 8, for example \"pack\"", a.works)));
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

    /// 用 cargo 编成 wasm（release），返回 .wasm 的路径。
    pub fn build(&self) -> Result<PathBuf> {
        if !self.dir.join("Cargo.toml").is_file() {
            // 没有源码：用 bin/ 下编好的。
            let wasm = self.dir.join(&self.m.command).with_extension("wasm");
            return if wasm.is_file() { Ok(wasm) } else { bail!(pick(format!("{} 下没有 Cargo.toml，也没有编好的 {}", self.dir.display(), wasm.display()), format!("{} has no Cargo.toml and no built {}", self.dir.display(), wasm.display()))) };
        }
        build(&self.dir)
    }
}

/// 用 cargo 把一个目录编成 wasm，返回 .wasm 的路径。
pub fn build(dir: &Path) -> Result<PathBuf> {
    let out = std::process::Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["build", "--release", "--quiet", "--target", "wasm32-unknown-unknown", "--message-format=json-render-diagnostics", "--manifest-path"])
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
        // cargo 回的路径可能没解开符号链接（macOS 的 /var 是 /private/var）：两边都解开再比。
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

/// 命令行给的是一个目录还是一个 .wasm、.cwasm 文件：回要跑的模块、名字、内存上限。
pub fn module_of(path: &Path) -> Result<(PathBuf, String, u64)> {
    if path.is_file() {
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("game").to_string();
        return Ok((path.to_path_buf(), name, 64));
    }
    let g = Game::open(path)?;
    Ok((g.build()?, g.m.name.clone(), g.m.memory_mb))
}

#[cfg(test)]
mod work_tests {
    use super::work_name_ok;

    #[test]
    fn work_file_names_must_be_safe_save_names_with_the_right_extension() {
        assert!(work_name_ok("sams-world.pack", "pack"));
        assert!(work_name_ok("我的关卡.pack", "pack"));
        for bad in [".pack", ".hidden.pack", "a/b.pack", "a..b.pack", "x.txt", "pack", "a\nb.pack"] {
            assert!(!work_name_ok(bad, "pack"), "{bad:?}");
        }
        assert!(!work_name_ok(&format!("{}.pack", "a".repeat(60)), "pack"));
    }
}
