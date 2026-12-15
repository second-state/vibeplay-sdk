//! The Market: log in, publish, show status, unpublish (QingOS ADR 0037). The server is vibeplay-api.
//!
//! ```text
//! POST /v1/login/start                    → {device_code, user_code, verification_uri, interval}
//! POST /v1/login/poll  {device_code}      → {pending} or {token, login}
//! POST /v1/publish     multipart: package, agree=yes, shot×3, source (only with --source)   header authorization: Bearer <token>
//! GET  /v1/status?name=                   → {login, apps: [...], rejected: [...]}
//! POST /v1/unpublish   {name, version?}
//! ```
//!
//! Login uses the GitHub device code: a person types the code in a browser; an agent cannot do it. The token is in ~/.config/vibeplay/market.json and does not go into the repository.
//! Before it publishes, this computer does the checks first (the server does them again): the manifest, 600 frames with no window, three screenshots, a package without `.cwasm`.

use crate::game::Game;
use crate::player::Player;
use crate::{pack, pick, script, source};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The address of the Market. `--market` and the `VIBEPLAY_MARKET` environment variable can change it (for a local test, use the wrangler dev address).
pub const DEFAULT: &str = "https://api.vibeplay.korekore.ai";
/// The game must run this number of frames with no window and no error before it can be published (ADR 0037, item 5).
const FRAMES: u64 = 600;
/// The frames for the screenshots. They go with the package.
const SHOTS: [u64; 3] = [60, 180, 420];
/// Names of the system: nobody can use them in the Market. The server checks this too.
/// The four preinstalled games (courier, ironcamp, skyfire, thunder) are not here: only the official account can publish them, and the server decides that.
const RESERVED: [&str; 10] = ["qing", "market", "settings", "agenda", "list", "family", "duck", "vibebuddy", "vibeplay", "full-block"];

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    market: String,
    token: String,
    login: String,
    /// The user agreed to the terms: they have the right to publish everything in the package. Asked only once.
    #[serde(default)]
    agreed: bool,
    /// Games whose author agreed to share the source (QingOS ADR 0044). Asked once for each game.
    #[serde(default)]
    public: Vec<String>,
}

fn file() -> Result<PathBuf> {
    Ok(crate::device::config_dir().context(pick("找不到 HOME", "Cannot find HOME."))?.join("market.json"))
}

fn saved() -> Option<Saved> {
    serde_json::from_slice(&std::fs::read(file().ok()?).ok()?).ok()
}

fn save(s: &Saved) -> Result<()> {
    let f = file()?;
    std::fs::create_dir_all(f.parent().unwrap())?;
    std::fs::write(&f, serde_json::to_vec_pretty(s)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// Which Market to use: `--market`, then the environment variable, then the one saved at login, then the default.
pub fn url(arg: Option<&str>) -> String {
    let u = arg.map(str::to_string).or_else(|| std::env::var("VIBEPLAY_MARKET").ok()).or_else(|| saved().map(|s| s.market)).unwrap_or_else(|| DEFAULT.into());
    u.trim().trim_end_matches('/').to_string()
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(120))).http_status_as_error(false).build().into()
}

/// The JSON of the response. If the status is not 2xx, return an error with the reason from the server.
fn reply(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>, market: &str) -> Result<Value> {
    let mut r = r.with_context(|| pick(format!("连不上集市 {market}"), format!("Cannot connect to the market {market}.")))?;
    let status = r.status().as_u16();
    let v: Value = r.body_mut().read_json().unwrap_or(Value::Null);
    match status {
        200..=299 => Ok(v),
        401 => bail!("{}", pick("集市不认这个登录：vibeplay login 再登一次", "The market does not accept this login. Run vibeplay login again.")),
        _ => bail!("{}", pick(format!("集市回 {status}：{}", v["error"].as_str().unwrap_or("没说原因")), format!("The market replied {status}: {}", v["error"].as_str().unwrap_or("no reason given")))),
    }
}

fn token(market: &str) -> Result<String> {
    match saved() {
        Some(s) if s.market == market && !s.token.is_empty() => Ok(s.token),
        Some(s) if !s.token.is_empty() => bail!("{}", pick(format!("登录的是 {}，不是 {market}：vibeplay login --market {market}", s.market), format!("You are logged in to {}, not to {market}. Run vibeplay login --market {market}.", s.market))),
        _ => bail!("{}", pick("还没登录：先 vibeplay login（要人在浏览器里点）", "You are not logged in. Run vibeplay login first. A person must click in the browser.")),
    }
}

pub fn login(market: &str) -> Result<()> {
    let a = agent();
    let start = reply(a.post(format!("{market}/v1/login/start")).header("accept-language", crate::lang()).send_json(json!({})), market)?;
    let code = start["device_code"].as_str().context(pick("集市没给 device_code", "The market did not send a device_code."))?;
    let mut every = start["interval"].as_u64().unwrap_or(5);
    let uri = start["verification_uri"].as_str().unwrap_or("https://github.com/login/device");
    let user_code = start["user_code"].as_str().unwrap_or("?");
    println!("{}", pick(format!("在浏览器里打开 {uri}"), format!("Open {uri} in the browser.")));
    println!("{}", pick(format!("输这个码：{user_code}"), format!("Type this code: {user_code}")));
    println!("{}", pick("等你在浏览器里点完……", "Waiting for you to finish in the browser..."));
    loop {
        std::thread::sleep(Duration::from_secs(every));
        let r = reply(a.post(format!("{market}/v1/login/poll")).header("accept-language", crate::lang()).send_json(json!({ "device_code": code })), market)?;
        if let Some(t) = r["token"].as_str() {
            let who = r["login"].as_str().unwrap_or("").to_string();
            // The same account logs in again: keep its agreement to the terms and to the shared sources.
            let same = saved().filter(|s| s.login == who);
            let agreed = same.as_ref().is_some_and(|s| s.agreed);
            let public = same.map(|s| s.public).unwrap_or_default();
            save(&Saved { market: market.into(), token: t.into(), login: who.clone(), agreed, public })?;
            let f = file()?;
            println!("{}", pick(format!("登录好了：{who}。令牌存在 {}", f.display()), format!("You are logged in as {who}. The token is in {}.", f.display())));
            return Ok(());
        }
        match r["pending"].as_str() {
            Some("authorization_pending") => {}
            Some("slow_down") => every += 5,
            Some("expired_token") => bail!("{}", pick("码过期了：再 vibeplay login", "The code expired. Run vibeplay login again.")),
            Some("access_denied") => bail!("{}", pick("在浏览器里点了取消", "You clicked cancel in the browser.")),
            other => bail!("{}", pick(format!("登录没成：{}", other.unwrap_or("集市没说原因")), format!("Login failed: {}", other.unwrap_or("the market gave no reason")))),
        }
    }
}

/// The manifest fields that the Market needs and that other commands do not check. The server checks them again.
fn check_manifest(g: &Game) -> Result<()> {
    let text = std::fs::read_to_string(g.dir.join("app.toml"))?;
    let v: toml::Value = toml::from_str(&text)?;
    let app = v.get("app").and_then(|a| a.as_table()).context(pick("app.toml 里没有 [app]", "app.toml has no [app] section."))?;
    let s = |k: &str| app.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let b = |k: &str| app.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
    let has = |k: &str| app.iter().any(|(key, x)| (key == k || key.strip_prefix(k).is_some_and(|r| r.len() == 3 && r.starts_with('_'))) && x.as_str().is_some_and(|s| !s.trim().is_empty()));
    let mut bad = Vec::new();
    let version = s("version");
    let parts: Vec<_> = version.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit())) {
        bad.push(pick(format!("version = \"{version}\"：要写成 x.y.z，每发一次往上加"), format!("version = \"{version}\": write it as x.y.z. Increase it each time you publish.")));
    }
    if RESERVED.contains(&g.m.name.as_str()) {
        bad.push(pick(format!("name = \"{}\"：是系统的名字，换一个", g.m.name), format!("name = \"{}\": the system uses this name. Use a different name.", g.m.name)));
    }
    if !has("title") {
        bad.push(pick("要有 title（可以再加 title_zh）", "Add a title. You can also add title_zh.").into());
    }
    if !has("description") {
        bad.push(pick("要有 description：集市上的一两句介绍（可以再加 description_zh）", "Add a description: one or two sentences for the market. You can also add description_zh.").into());
    }
    if g.m.cover.is_empty() {
        bad.push(pick("要有 cover：assets/ 下的一张 PNG", "Add a cover: a PNG file in assets/.").into());
    }
    if let Some(langs) = app.get("langs") {
        let ok = langs.as_array().is_some_and(|l| !l.is_empty() && l.iter().all(|x| matches!(x.as_str(), Some("en" | "zh"))));
        if !ok {
            bad.push(pick("langs 只能写 en、zh（游戏暂时不支持别的语言）", "langs can only contain en and zh. Games do not support other languages yet.").into());
        }
    }
    if b("mcu") {
        bad.push(pick("要 mcu 的 app 集市不收", "The market does not accept apps that need mcu.").into());
    }
    if v.get("agent").is_some() {
        bad.push(pick("带人格（[[agent]]）的 app 集市不收", "The market does not accept apps with a persona ([[agent]]).").into());
    }
    if b("network") && app.get("hosts").and_then(|h| h.as_array()).is_none_or(|h| h.is_empty()) {
        bad.push(pick("要网（network = true）就要写 hosts：要连的地址", "If the app uses the network (network = true), add hosts: the addresses it connects to.").into());
    }
    if !bad.is_empty() {
        bail!("{}", pick(format!("发到集市前，app.toml 还要改几处：\n  - {}", bad.join("\n  - ")), format!("Before you publish to the market, fix these items in app.toml:\n  - {}", bad.join("\n  - "))));
    }
    Ok(())
}

/// Run 600 frames with no window and take three screenshots on the way. Returns the bytes of each PNG.
fn trial(g: &Game, wasm: &Path) -> Result<Vec<Vec<u8>>> {
    qfull::full::set_lang("en");
    let mut p = Player::load(wasm, None, g.m.memory_mb)?;
    let scale = if p.full().format() == qfull::full::Format::Rgb565 { 1 } else { 3 };
    let dir = std::env::temp_dir().join(format!("vibeplay-publish-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let none = script::Script::default();
    let mut shots = Vec::new();
    for at in SHOTS {
        p.run(at - p.frame_no, &none, |_, _| {}).context(pick("不开窗口跑的时候出错了：先修好再发", "The game failed during the headless run. Fix it before you publish."))?;
        let f = dir.join(format!("{at}.png"));
        p.shot(&f, scale, None)?;
        shots.push(std::fs::read(&f)?);
    }
    p.run(FRAMES - p.frame_no, &none, |_, _| {}).context(pick("不开窗口跑的时候出错了：先修好再发", "The game failed during the headless run. Fix it before you publish."))?;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(shots)
}

/// Ask about the terms once. Only a terminal with a person can answer.
fn agree(s: &mut Saved) -> Result<()> {
    if s.agreed {
        return Ok(());
    }
    println!("{}", pick("发到集市以前要同意一条：包里的代码、画面、声音、名字，你都有权发布，不侵犯别人的权利。", "Before you publish to the market, you must agree to one term: you have the right to publish all the code, images, sounds, and names in the package. They do not infringe the rights of other people."));
    println!("{}", pick("违反的 app 会被下架，已经装了的也可能被停用。", "The market removes apps that break this term. It can also stop copies that are already installed."));
    print!("{}", pick("同意吗？输 yes 回车：", "Do you agree? Type yes and press Enter: "));
    std::io::stdout().flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    if line.trim() != "yes" {
        bail!("{}", pick("没同意，不发。要人自己在终端里答这一条", "You did not agree. The app is not published. A person must answer this in the terminal."));
    }
    s.agreed = true;
    save(s)
}

/// List the source files that will be public. Ask the author the first time this game shares its source. Only a terminal with a person can answer.
fn agree_source(s: &mut Saved, name: &str, src: &source::Source) -> Result<()> {
    let kb = src.bytes.len().div_ceil(1024);
    println!("{}", pick(format!("要公开的源码（开源协议 {}，压缩后 {kb} KB）：", src.license), format!("Source code to make public (license {}, {kb} KB compressed):", src.license)));
    for (f, size) in &src.files {
        println!("  {f}  {} KB", size.div_ceil(1024));
    }
    for c in &src.changed {
        println!("{}", pick(format!("  Cargo.toml 改了：{c}（别人才编得了，你的文件不动）"), format!("  Cargo.toml changed: {c}. This lets other people build it. Your file does not change.")));
    }
    if s.public.iter().any(|n| n == name) {
        return Ok(());
    }
    println!("{}", pick(format!("公开以后，谁都能看、能下载，能照 {} 开源协议改了再发布。下架或者被停用以后，集市不再给这份源码。", src.license), format!("After you make it public, all people can read and download it. They can change it and publish it again under the {} license. If the app is removed or stopped, the market stops giving out this source code.", src.license)));
    println!("{}", pick("换开源协议：在 app.toml 的 [app] 里写 license = \"...\"（SPDX 的写法）。", "To use a different license, write license = \"...\" in the [app] section of app.toml (an SPDX identifier)."));
    print!("{}", pick(format!("公开 {name} 的源码吗？输 yes 回车："), format!("Make the source code of {name} public? Type yes and press Enter: ")));
    std::io::stdout().flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    if line.trim() != "yes" {
        bail!("{}", pick("没答应公开，不发。不想公开源码就去掉 --source。要人自己在终端里答这一条", "You did not agree to make the source public. The app is not published. If you do not want to make the source public, remove --source. A person must answer this in the terminal."));
    }
    s.public.push(name.to_string());
    save(s)
}

/// The multipart body: a list of (name, file name, bytes).
fn multipart(parts: &[(&str, Option<&str>, &[u8])]) -> (String, Vec<u8>) {
    let boundary = format!("vibeplay{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
    let mut body = Vec::new();
    for (name, file, bytes) in parts {
        body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"").as_bytes());
        if let Some(f) = file {
            body.extend_from_slice(format!("; filename=\"{f}\"\r\nContent-Type: application/octet-stream").as_bytes());
        }
        body.extend_from_slice(b"\r\n\r\n");
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

pub fn publish(dir: &Path, market: &str, with_source: bool) -> Result<()> {
    let token = token(market)?;
    let g = Game::open(dir)?;
    check_manifest(&g)?;
    println!("{}", pick(format!("编、不开窗口跑 {FRAMES} 帧、截图……"), format!("Building, running {FRAMES} frames headless, taking screenshots...")));
    let wasm = g.build()?;
    let shots = trial(&g, &wasm)?;
    let (pkg, _) = pack::pack(dir, None)?;
    let src = with_source.then(|| source::pack(dir)).transpose()?;
    let mut s = saved().unwrap_or_default();
    agree(&mut s)?;
    if let Some(src) = &src {
        agree_source(&mut s, &g.m.name, src)?;
    }
    let mut parts: Vec<(&str, Option<&str>, &[u8])> = vec![("package", Some("app.vp"), &pkg), ("agree", None, b"yes")];
    if let Some(src) = &src {
        parts.push(("source", Some("source.tar.gz"), &src.bytes));
    }
    for (i, shot) in shots.iter().enumerate() {
        parts.push(("shot", Some(["1.png", "2.png", "3.png"][i]), shot));
    }
    let (ctype, body) = multipart(&parts);
    println!("{}", pick(format!("传 {} KB……", pkg.len() / 1024), format!("Uploading {} KB...", pkg.len() / 1024)));
    let r = reply(agent().post(format!("{market}/v1/publish")).header("accept-language", crate::lang()).header("authorization", format!("Bearer {token}")).header("content-type", ctype).send(&body[..]), market)?;
    let sha = r["sha256"].as_str().unwrap_or("");
    let (n, v, short) = (r["name"].as_str().unwrap_or(""), r["version"].as_str().unwrap_or(""), sha.get(..8).unwrap_or(sha));
    println!("{}", pick(format!("上架了：{n} {v}（sha256 {short}）。掌机下次打开集市就看得到。"), format!("Published: {n} {v} (sha256 {short}). Handhelds show it the next time they open the market.")));
    if src.is_some() {
        println!("{}", pick(format!("源码也公开了：{market}/src/{n}/{v}.tar.gz"), format!("The source code is also public: {market}/src/{n}/{v}.tar.gz")));
    }
    Ok(())
}

pub fn status(name: Option<&str>, market: &str) -> Result<()> {
    let token = token(market)?;
    let mut req = agent().get(format!("{market}/v1/status")).header("accept-language", crate::lang()).header("authorization", format!("Bearer {token}"));
    if let Some(n) = name {
        req = req.query("name", n);
    }
    let r = reply(req.call(), market)?;
    let who = r["login"].as_str().unwrap_or("?");
    println!("{}", pick(format!("{who} 在 {market} 上的 app："), format!("Apps of {who} on {market}:")));
    let apps = r["apps"].as_array().cloned().unwrap_or_default();
    if apps.is_empty() {
        println!("{}", pick("  还没有。vibeplay publish 发一个。", "  None yet. Run vibeplay publish to publish one."));
    }
    for a in &apps {
        let state = match a["state"].as_str() {
            Some("stopped") => pick(format!("被集市停用了：{}", a["stop_reason"].as_str().unwrap_or("")), format!("stopped by the market: {}", a["stop_reason"].as_str().unwrap_or(""))),
            Some("removed") => pick("被集市下架了", "removed by the market").into(),
            _ => pick("在集市上", "on the market").into(),
        };
        let (n, installs, plays) = (a["name"].as_str().unwrap_or("?"), &a["installs"], &a["plays"]);
        println!("{}", pick(format!("  {n}  {state}  掌机上装了 {installs} 次，网页里玩了 {plays} 次"), format!("  {n}  {state}  installed {installs} times on handhelds, played {plays} times on the web")));
        for v in a["versions"].as_array().into_iter().flatten() {
            let listed = if v["listed"].as_bool() == Some(true) { pick("上架", "listed") } else { pick("下架了", "removed") };
            println!("    {}  {listed}  {}", v["version"].as_str().unwrap_or("?"), v["created"].as_str().unwrap_or("").get(..10).unwrap_or(""));
        }
    }
    let rejected = r["rejected"].as_array().cloned().unwrap_or_default();
    if !rejected.is_empty() {
        println!("{}", pick("最近没过的：", "Recent rejections:"));
        for x in &rejected {
            println!("  {}  {}  {}", x["at"].as_str().unwrap_or("").get(..16).unwrap_or(""), x["name"].as_str().unwrap_or("-"), x["error"].as_str().unwrap_or(""));
        }
    }
    Ok(())
}

pub fn unpublish(name: &str, version: Option<&str>, market: &str) -> Result<()> {
    let token = token(market)?;
    let body = match version {
        Some(v) => json!({ "name": name, "version": v }),
        None => json!({ "name": name }),
    };
    reply(agent().post(format!("{market}/v1/unpublish")).header("accept-language", crate::lang()).header("authorization", format!("Bearer {token}")).send_json(body), market)?;
    match version {
        Some(v) => println!("{}", pick(format!("{name} {v} 下架了。已经装了的掌机照常用。"), format!("{name} {v} is removed. Handhelds that have it installed can still use it."))),
        None => println!("{}", pick(format!("{name} 下架了。已经装了的掌机照常用，只是没有更新。"), format!("{name} is removed. Handhelds that have it installed can still use it, but they get no updates."))),
    }
    Ok(())
}
