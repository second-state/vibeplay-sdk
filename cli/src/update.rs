//! New versions: after a command, print one line about it (checks once a day at most). `vibeplay update` reinstalls for the user.
//!
//! The latest version is the latest GitHub release. `vibeplay update` runs the install.sh of that release.
//! The check gets only the address of the release. It sends nothing about this computer or this person. The result is in ~/.config/vibeplay/update.json.
//! VIBEPLAY_NO_UPDATE_CHECK=1 turns the check off. In CI (when the CI environment variable is set), there is no check.

use crate::pick;
use anyhow::{anyhow, bail, Context, Result};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const REPO: &str = "https://github.com/second-state/vibeplay-sdk";
/// install.sh exits with this code when the release has no program that works on this computer.
const NO_PROGRAM: i32 = 3;
/// The time between two checks.
const EVERY: u64 = 24 * 3600;

/// The version on this computer.
fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// The arguments of cargo that install `version`. `--locked` uses the dependency versions that the release was tested with.
fn install_args(version: &str) -> Vec<String> {
    ["install", "--locked", "--git", REPO, "--tag", &format!("v{version}"), "vibeplay-cli", "--force"].map(String::from).to_vec()
}

/// Read the version from the address of a release: `.../releases/tag/v<version>`.
fn version_in(url: &str) -> Option<String> {
    Some(url.split_once("/releases/tag/v")?.1.to_string())
}

/// Compare `major.minor.patch`. A part that is not a number counts as 0. Is `a` newer than `b`?
fn newer(a: &str, b: &str) -> bool {
    let n = |s: &str| -> [u64; 3] {
        let mut r = [0; 3];
        for (x, p) in r.iter_mut().zip(s.split('-').next().unwrap_or("").split('.')) {
            *x = p.parse().unwrap_or(0);
        }
        r
    };
    n(a) > n(b)
}

fn agent(secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(secs))).build().into()
}

/// Get the version of the latest release. Give up after `secs` seconds. `/releases/latest` redirects to the address of the release.
fn latest(secs: u64) -> Result<String> {
    let page = agent(secs).head(format!("{REPO}/releases/latest")).config().max_redirects(0).build().call()?;
    let url = page.headers().get("location").and_then(|v| v.to_str().ok()).context("no redirect to a release")?;
    version_in(url).with_context(|| format!("no version in {url}"))
}

/// Run the install.sh of release `version`. It replaces this program. Returns false if the release has no program that works on this computer.
fn install_release(version: &str) -> Result<bool> {
    if cfg!(windows) {
        return Ok(false);
    }
    let script = agent(30).get(format!("{REPO}/releases/download/v{version}/install.sh")).call()?.body_mut().read_to_string()?;
    let exe = std::env::current_exe()?.canonicalize()?;
    let status = std::process::Command::new("sh")
        .args(["-c", &script])
        .env("VIBEPLAY_VERSION", version)
        .env("VIBEPLAY_INSTALL_DIR", exe.parent().context("no directory")?)
        .status()?;
    match status.code() {
        Some(0) => Ok(true),
        Some(NO_PROGRAM) => Ok(false),
        _ => bail!("install.sh: {status}"),
    }
}

fn cache() -> Option<PathBuf> {
    Some(crate::device::config_dir()?.join("update.json"))
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Call this after a command. If there is a new version, print one line on stderr (stdout is for the output of the command). If the last check was less than a day ago, use its result.
/// If the check fails (no network, timeout), print nothing and check again tomorrow.
pub fn hint() {
    if std::env::var_os("VIBEPLAY_NO_UPDATE_CHECK").is_some_and(|v| !v.is_empty()) || std::env::var_os("CI").is_some() {
        return;
    }
    let Some(path) = cache() else { return };
    let saved: Option<serde_json::Value> = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let fresh = saved.as_ref().and_then(|v| v["checked"].as_u64()).is_some_and(|t| now().saturating_sub(t) < EVERY);
    let latest = if fresh {
        saved.as_ref().and_then(|v| v["latest"].as_str().map(String::from))
    } else {
        let got = latest(2).ok();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&path, serde_json::json!({ "checked": now(), "latest": got }).to_string());
        got
    };
    if let Some(l) = latest.filter(|l| newer(l, current())) {
        eprintln!(
            "{}",
            pick(
                format!("\nvibeplay {l} 出来了（这台是 {}）。升级：vibeplay update", current()),
                format!("\nvibeplay {l} is out (this computer has {}). To update: vibeplay update", current())
            )
        );
    }
}

/// `vibeplay update`: if there is a newer release, install its program. If it has no program for this computer, build it with `cargo install`.
pub fn run() -> Result<()> {
    let l = latest(15).map_err(|e| anyhow!("{}", pick(format!("查不了最新的版本：{e:#}"), format!("Cannot check the latest version: {e:#}"))))?;
    if !newer(&l, current()) {
        println!("{}", pick(format!("已经是最新的：{}", current()), format!("Already up to date: {}", current())));
        return Ok(());
    }
    println!("{}", pick(format!("升级 {} → {l}", current()), format!("Updating {} → {l}", current())));
    let done = install_release(&l).map_err(|e| anyhow!("{}", pick(format!("没装上：{e:#}"), format!("The update failed: {e:#}"))))?;
    if !done {
        let args = install_args(&l);
        let line = format!("cargo {}", args.join(" "));
        println!("{}", pick(format!("没有这台电脑能用的现成程序，自己编：{line}"), format!("There is no ready program for this computer. Building it: {line}")));
        let ok = std::process::Command::new("cargo").args(&args).status().map(|s| s.success()).unwrap_or(false);
        if !ok {
            bail!(pick(format!("没装上。自己在终端里跑：{line}"), format!("The update failed. Run this in your terminal: {line}")));
        }
    }
    // Drop the saved result: the next command checks again.
    if let Some(p) = cache() {
        let _ = std::fs::remove_file(p);
    }
    println!(
        "{}",
        pick(
            "装好了。给 agent 的说明可能也改了：在你自己的终端里再跑一次 vibeplay skill install，然后重开 Claude Code 或 Codex。",
            "Done. The instructions for agents can also change: run vibeplay skill install again in your own terminal, then restart Claude Code or Codex."
        )
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare() {
        assert!(newer("0.4.2", "0.4.1"));
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("1.0.0", "0.99.0"));
        assert!(!newer("0.4.1", "0.4.1"));
        assert!(!newer("0.4.0", "0.4.1"));
        assert!(!newer("x", "0.4.1"), "a bad number counts as 0");
    }

    #[test]
    fn reads_the_version_from_the_release_address() {
        assert_eq!(version_in("https://github.com/second-state/vibeplay-sdk/releases/tag/v0.4.4").as_deref(), Some("0.4.4"));
        assert_eq!(version_in("https://github.com/second-state/vibeplay-sdk/releases"), None, "there is no release");
    }

    /// install.sh and this file must agree on the exit code and on the cargo command.
    #[test]
    fn agrees_with_install_sh() {
        let script = include_str!("../../install.sh");
        assert!(script.contains(&format!("Exit code {NO_PROGRAM}:")));
        assert!(script.contains(&format!("\" {NO_PROGRAM} ;;")));
        assert!(script.contains(&format!("cargo {}", install_args("$version").join(" ").replace(REPO, "$REPO"))));
    }
}
