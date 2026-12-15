//! Pack a game into `<name>.vp`. It is a tar.gz that holds one app directory:
//!
//! ```text
//! app.toml
//! bin/<name>.wasm     the game itself; the browser version uses it too
//! bin/<name>.cwasm    the native code built for the handheld (command in the manifest points to it)
//! assets/…            the cover and other assets
//! ```
//!
//! Packages for push and for the TF card contain the `.cwasm`. The handheld does not compile at install, so it is compiled here. If a system update changes wasmtime, pack the game again.
//! Packages for the Market do not contain the `.cwasm`: the handheld compiles the `.wasm` itself and does not run native code that other people built (QingOS ADR 0039).

use crate::game::Game;
use crate::pick;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// The target triple of the handheld.
pub const DEVICE_TARGET: &str = "aarch64-unknown-linux-musl";

/// Make a package. Returns its bytes and the game. If `target` is None, there is no `.cwasm` (a package for the Market).
pub fn pack(dir: &Path, target: Option<&str>) -> Result<(Vec<u8>, Game)> {
    let g = Game::open(dir)?;
    let wasm_path = g.build()?;
    let wasm = std::fs::read(&wasm_path)?;
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best()));
    let add = |tar: &mut tar::Builder<_>, name: &str, bytes: &[u8]| -> Result<()> {
        let mut h = tar::Header::new_gnu();
        h.set_size(bytes.len() as u64);
        h.set_mode(0o644);
        h.set_mtime(0);
        h.set_cksum();
        tar.append_data(&mut h, name, bytes)?;
        Ok(())
    };
    add(&mut tar, "app.toml", &std::fs::read(dir.join("app.toml"))?)?;
    let cmd = g.m.command.clone();
    add(&mut tar, &cmd.replace(".cwasm", ".wasm"), &wasm)?;
    if let Some(target) = target {
        let cwasm = qfull::precompile(&wasm, Some(target)).with_context(|| pick(format!("给 {target} 编不了"), format!("Cannot compile for {target}")))?;
        add(&mut tar, &cmd, &cwasm)?;
    }
    for f in files(&dir.join("assets"))? {
        let rel = f.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/");
        add(&mut tar, &rel, &std::fs::read(&f)?)?;
    }
    let bytes = tar.into_inner()?.finish()?;
    Ok((bytes, g))
}

/// All files in a directory, sorted (so each package comes out the same). Empty if the directory does not exist.
fn files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            out.extend(files(&p)?);
        } else if !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
            out.push(p);
        }
    }
    out.sort();
    Ok(out)
}
