//! The source that an author chooses to share (QingOS ADR 0044). Packed only for `vibeplay publish --source`.
//!
//! It does not pack the whole directory, because that holds things like `target/` (several GB) and `.env`. It takes only these, and nothing else:
//!
//! ```text
//! Cargo.toml  Cargo.lock  app.toml  src/…  assets/…
//! ```
//!
//! Checks before it packs: 2 MB at most after compression, and no strings that look like a key. The server checks again.
//!
//! Other people must be able to build the `Cargo.toml`. If `vibeplay` is a local path dependency, it becomes a git dependency on this SDK version.
//! Values that come from the workspace, such as `version`, become the values that the workspace has. Other local path dependencies are refused.

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

/// The largest size after compression. The same as on the server.
pub const MAX: usize = 2 << 20;
/// The license when `app.toml` has no `license`.
pub const DEFAULT_LICENSE: &str = "MIT";

/// The packed source: the bytes of the tar.gz, and each file in it (relative path, number of bytes).
pub struct Source {
    pub bytes: Vec<u8>,
    pub files: Vec<(String, u64)>,
    pub license: String,
    /// What changed in the published Cargo.toml so that other people can build it.
    pub changed: Vec<String>,
}

/// The files to take, sorted.
fn pick(dir: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for f in ["Cargo.toml", "Cargo.lock", "app.toml"] {
        if dir.join(f).is_file() {
            out.push(f.to_string());
        }
    }
    for sub in ["src", "assets"] {
        for p in walk(&dir.join(sub))? {
            out.push(p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
    out.sort();
    Ok(out)
}

/// The files in a directory, without hidden files. Empty if the directory does not exist.
fn walk(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
            continue;
        }
        if p.is_dir() {
            out.extend(walk(&p)?);
        } else {
            out.push(p);
        }
    }
    Ok(out)
}

/// What a key looks like: its prefix, the characters after it, the minimum number of them, and the name of the key.
type Rule = (&'static str, fn(u8) -> bool, usize, &'static str);

/// Find a string that looks like a key. Returns what it looks like. The server does the same check.
pub fn secret(text: &str) -> Option<&'static str> {
    let run = |at: usize, ok: fn(u8) -> bool| text.as_bytes()[at..].iter().take_while(|b| ok(**b)).count();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    let alnum = |b: u8| b.is_ascii_alphanumeric();
    let upper = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit();
    let starts = |at: usize| at == 0 || !word(text.as_bytes()[at - 1]);
    if text.contains("PRIVATE KEY-----") {
        return Some(crate::pick("私钥", "a private key"));
    }
    let rules: [Rule; 9] = [
        ("sk-", word, 20, crate::pick("以 sk- 开头的 key", "a key that starts with sk-")),
        ("ghp_", alnum, 30, crate::pick("GitHub 令牌", "a GitHub token")),
        ("gho_", alnum, 30, crate::pick("GitHub 令牌", "a GitHub token")),
        ("ghu_", alnum, 30, crate::pick("GitHub 令牌", "a GitHub token")),
        ("ghs_", alnum, 30, crate::pick("GitHub 令牌", "a GitHub token")),
        ("ghr_", alnum, 30, crate::pick("GitHub 令牌", "a GitHub token")),
        ("AKIA", upper, 16, crate::pick("AWS key", "an AWS key")),
        ("AIza", word, 35, crate::pick("Google key", "a Google key")),
        ("xoxb-", word, 10, crate::pick("Slack 令牌", "a Slack token")),
    ];
    for (head, ok, min, what) in rules {
        for (at, _) in text.match_indices(head) {
            if starts(at) && run(at + head.len(), ok) >= min {
                return Some(what);
            }
        }
    }
    None
}

/// The license: `license` in `[app]` of `app.toml`. The default is MIT.
fn license(dir: &Path) -> Result<String> {
    let t: toml::Value = toml::from_str(&std::fs::read_to_string(dir.join("app.toml"))?).context(crate::pick("app.toml 读不了", "Cannot read app.toml."))?;
    Ok(t.get("app").and_then(|a| a.get("license")).and_then(|l| l.as_str()).filter(|l| !l.trim().is_empty()).unwrap_or(DEFAULT_LICENSE).to_string())
}

/// The SDK repository: other people get `vibeplay` from here when they build.
const REPO: &str = "https://github.com/second-state/vibeplay-sdk";

/// Go up the directories to find the Cargo.toml of the workspace.
fn workspace(dir: &Path) -> Option<toml::Table> {
    for d in dir.ancestors().skip(1) {
        if let Ok(Ok(t)) = std::fs::read_to_string(d.join("Cargo.toml")).map(|s| s.parse::<toml::Table>()) {
            if t.contains_key("workspace") {
                return Some(t);
            }
        }
    }
    None
}

/// The published `Cargo.toml`, which other people can build. Returns the new bytes and what changed (empty if nothing changed).
fn portable_cargo(dir: &Path) -> Result<(Vec<u8>, Vec<String>)> {
    let raw = std::fs::read_to_string(dir.join("Cargo.toml")).context(crate::pick("读不了 Cargo.toml", "Cannot read Cargo.toml."))?;
    let mut t: toml::Table = raw.parse().context(crate::pick("Cargo.toml 读不了", "Cannot parse Cargo.toml."))?;
    let mut changed = Vec::new();
    if let Some(pkg) = t.get_mut("package").and_then(|p| p.as_table_mut()) {
        let ws = workspace(dir);
        let shared = ws.as_ref().and_then(|w| w.get("workspace")?.get("package")?.as_table().cloned()).unwrap_or_default();
        for (k, v) in pkg.iter_mut() {
            if v.get("workspace").and_then(|w| w.as_bool()) == Some(true) {
                *v = shared.get(k).cloned().with_context(|| crate::pick(format!("Cargo.toml 的 {k} 从 workspace 继承，workspace 里没写"), format!("Cargo.toml gets {k} from the workspace, but the workspace does not set it.")))?;
                changed.push(crate::pick(format!("{k} 写成 workspace 里的值"), format!("{k} set to the workspace value")));
            }
        }
    }
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let Some(deps) = t.get_mut(section).and_then(|d| d.as_table_mut()) else { continue };
        for (name, v) in deps.iter_mut() {
            let local = v.get("path").is_some() || v.get("workspace").and_then(|w| w.as_bool()) == Some(true);
            if !local {
                continue;
            }
            if name != "vibeplay" {
                bail!("{}", crate::pick(format!("Cargo.toml 的 {name} 是本机的依赖，别人编不了。换成 crates.io 或 git 的依赖再发"), format!("In Cargo.toml, {name} is a local dependency. Other people cannot build it. Change it to a crates.io or git dependency, then publish.")));
            }
            let mut git = toml::Table::new();
            git.insert("git".into(), REPO.into());
            git.insert("tag".into(), format!("v{}", env!("CARGO_PKG_VERSION")).into());
            *v = git.into();
            changed.push(crate::pick(format!("vibeplay 换成 git 依赖（v{}）", env!("CARGO_PKG_VERSION")), format!("vibeplay changed to a git dependency (v{})", env!("CARGO_PKG_VERSION"))));
        }
    }
    if changed.is_empty() {
        return Ok((raw.into_bytes(), changed));
    }
    Ok((toml::to_string(&t)?.into_bytes(), changed))
}

/// Pack the source. If something is wrong, return an error that names the file.
pub fn pack(dir: &Path) -> Result<Source> {
    let names = pick(dir)?;
    for need in ["Cargo.toml", "app.toml"] {
        if !names.iter().any(|n| n == need) {
            bail!("{}", crate::pick(format!("源码里要有 {need}"), format!("The source code must contain {need}.")));
        }
    }
    if !names.iter().any(|n| n.starts_with("src/")) {
        bail!("{}", crate::pick("源码里要有 src/", "The source code must contain src/."));
    }
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best()));
    let mut files = Vec::new();
    let (cargo, changed) = portable_cargo(dir)?;
    for n in &names {
        let bytes = if n == "Cargo.toml" { cargo.clone() } else { std::fs::read(dir.join(n)).with_context(|| crate::pick(format!("读不了 {n}"), format!("Cannot read {n}.")))? };
        if let Some(what) = secret(&String::from_utf8_lossy(&bytes)) {
            bail!("{}", crate::pick(format!("{n} 里像有{what}。拿掉再发（服务端也会查）"), format!("{n} seems to contain {what}. Remove it, then publish. The server also checks.")));
        }
        let mut h = tar::Header::new_gnu();
        h.set_size(bytes.len() as u64);
        h.set_mode(0o644);
        h.set_mtime(0);
        h.set_cksum();
        tar.append_data(&mut h, n, &bytes[..])?;
        files.push((n.clone(), bytes.len() as u64));
    }
    let bytes = tar.into_inner()?.finish()?;
    if bytes.len() > MAX {
        let mut big = files.clone();
        big.sort_by_key(|f| std::cmp::Reverse(f.1));
        let top: Vec<String> = big.iter().take(3).map(|(n, s)| crate::pick(format!("{n}（{} KB）", s / 1024), format!("{n} ({} KB)", s / 1024))).collect();
        bail!("{}", crate::pick(format!("源码压缩后 {} KB，超过 {} MB。最大的是：{}", bytes.len() / 1024, MAX >> 20, top.join("、")), format!("The compressed source code is {} KB. The limit is {} MB. The largest files are: {}", bytes.len() / 1024, MAX >> 20, top.join(", "))));
    }
    Ok(Source { bytes, files, license: license(dir)?, changed })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(tag: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vibeplay-src-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (n, b) in files {
            let p = dir.join(n);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b).unwrap();
        }
        dir
    }

    #[test]
    fn only_the_listed_files_go_in() {
        let dir = game("listed", &[
            ("Cargo.toml", b"[package]\nname = \"sky\"\n"),
            ("app.toml", b"[app]\nname = \"sky\"\nlicense = \"Apache-2.0\"\n"),
            ("src/lib.rs", b"fn x() {}\n"),
            ("assets/cover.png", b"png"),
            ("target/release/sky.wasm", b"big"),
            (".env", b"KEY=1"),
            ("src/.secret", b"x"),
            ("notes.md", b"x"),
        ]);
        let s = pack(&dir).unwrap();
        let names: Vec<&str> = s.files.iter().map(|f| f.0.as_str()).collect();
        assert_eq!(names, ["Cargo.toml", "app.toml", "assets/cover.png", "src/lib.rs"]);
        assert_eq!(s.license, "Apache-2.0");
        assert_eq!(pack(&dir).unwrap().bytes, s.bytes, "each pack gives the same bytes");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_local_vibeplay_becomes_a_git_dependency() {
        let root = game("ws", &[("Cargo.toml", b"[workspace]\nmembers = []\n[workspace.package]\nversion = \"0.3.0\"\nedition = \"2021\"\n")]);
        let dir = root.join("examples/sky");
        for (n, b) in [
            ("Cargo.toml", "[package]\nname = \"sky\"\nversion.workspace = true\nedition.workspace = true\n\n[dependencies]\nvibeplay = { path = \"../../vibeplay\" }\n"),
            ("app.toml", "[app]\nname = \"sky\"\n"),
            ("src/lib.rs", "fn x() {}\n"),
        ] {
            std::fs::create_dir_all(dir.join(n).parent().unwrap()).unwrap();
            std::fs::write(dir.join(n), b).unwrap();
        }
        let (bytes, changed) = portable_cargo(&dir).unwrap();
        let t: toml::Table = String::from_utf8(bytes).unwrap().parse().unwrap();
        assert_eq!(t["package"]["version"].as_str(), Some("0.3.0"));
        assert_eq!(t["package"]["edition"].as_str(), Some("2021"));
        assert_eq!(t["dependencies"]["vibeplay"]["git"].as_str(), Some(REPO));
        assert_eq!(changed.len(), 3);
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"sky\"\n[dependencies]\nmine = { path = \"../mine\" }\n").unwrap();
        assert!(portable_cargo(&dir).unwrap_err().to_string().contains("mine"));
        std::fs::write(dir.join("Cargo.toml"), "# keep this comment\n[package]\nname = \"sky\"\n").unwrap();
        assert_eq!(portable_cargo(&dir).unwrap(), (b"# keep this comment\n[package]\nname = \"sky\"\n".to_vec(), vec![]), "no change needed, so the bytes stay the same");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The source of the four sample games builds outside the SDK too (needs a network: it gets vibeplay from git). Run it with `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn the_examples_build_from_their_source() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for name in ["courier", "ironcamp", "skyfire", "thunder"] {
            let src = pack(&root.join("examples").join(name)).unwrap();
            let out = std::env::temp_dir().join(format!("vibeplay-src-build-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&out);
            std::fs::create_dir_all(&out).unwrap();
            tar::Archive::new(flate2::read::GzDecoder::new(&src.bytes[..])).unpack(&out).unwrap();
            let ok = std::process::Command::new("cargo")
                .args(["build", "--release", "--quiet", "--target", "wasm32-unknown-unknown", "--manifest-path"])
                .arg(out.join("Cargo.toml"))
                .env("CARGO_TARGET_DIR", std::env::temp_dir().join("vibeplay-src-build-target"))
                .status()
                .unwrap()
                .success();
            assert!(ok, "the source of {name} does not build on its own");
            let _ = std::fs::remove_dir_all(&out);
        }
    }

    #[test]
    fn keys_and_missing_files_are_refused() {
        let dir = game("key", &[("Cargo.toml", b"[package]\nname = \"sky\"\n"), ("app.toml", b"[app]\n"), ("src/lib.rs", b"const K: &str = \"sk-abcdefghijklmnopqrstuvwxyz\";")]);
        assert!(pack(&dir).err().unwrap().to_string().contains("src/lib.rs"));
        let _ = std::fs::remove_dir_all(&dir);
        let dir = game("nocargo", &[("app.toml", b"[app]\n")]);
        assert!(pack(&dir).err().unwrap().to_string().contains("Cargo.toml"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_looks_like_a_key() {
        assert_eq!(secret("-----BEGIN PRIVATE KEY-----"), Some(crate::pick("私钥", "a private key")));
        assert_eq!(secret("token = ghp_0123456789abcdefghijklmnopqrstuvwxyz"), Some(crate::pick("GitHub 令牌", "a GitHub token")));
        assert_eq!(secret("AKIAABCDEFGHIJKLMNOP"), Some(crate::pick("AWS key", "an AWS key")));
        assert_eq!(secret("let task-done = 1; // ask-me"), None, "sk- inside a word does not count");
        assert_eq!(secret("sk-short"), None);
        assert_eq!(secret("fn main() {}"), None);
    }
}
