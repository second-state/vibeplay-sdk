//! The web version: one HTML file that holds the .wasm and the assets of the game. Double-click it to play, send it to other people, or put it on the web.
//! The host is web/player.js: its screen, keys, synthesizer and saves work the same way as on the handheld.

use crate::game::Game;
use crate::pick;
use anyhow::Result;
use std::path::Path;

const PAGE: &str = include_str!("../../web/page.html");
const PLAYER: &str = include_str!("../../web/player.js");
const REMOTE: &str = include_str!("../../web/remote.js");

fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// Text in HTML: escape `<` and `&` in the title.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Make a web version. Returns the HTML.
pub fn page(dir: &Path) -> Result<String> {
    let g = Game::open(dir)?;
    if !g.m.frame.is_empty() {
        anyhow::bail!(pick(format!("网页版还只认 240×160 的游戏：{} 写了 frame = \"{}\"", g.m.name, g.m.frame), format!("The web version accepts only 240×160 games for now. {} has frame = \"{}\"", g.m.name, g.m.frame)));
    }
    let wasm = std::fs::read(g.build()?)?;
    let mut assets = serde_json::Map::new();
    let adir = dir.join("assets");
    if adir.is_dir() {
        for e in std::fs::read_dir(&adir)? {
            let p = e?.path();
            if p.is_file() {
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                assets.insert(name, b64(&std::fs::read(&p)?).into());
            }
        }
    }
    let title = g.m.title_in("en").to_string();
    let data = serde_json::json!({ "name": g.m.name, "title": { "en": title, "zh": g.m.title_in("zh") }, "wasm": b64(&wasm), "assets": assets });
    // JSON inside <script>: change `</` to `<\/`, so it cannot close the script early.
    let data = data.to_string().replace("</", "<\\/");
    Ok(PAGE.replace("{{title}}", &escape(&title)).replace("{{data}}", &data).replace("{{player}}", PLAYER))
}

/// The web version with no game: when it opens, it gets a .vp from `?pkg=` in the address, then plays it. The Market web page uses it.
pub fn remote_page() -> String {
    PAGE.replace("{{title}}", "VibePlay")
        .replace("<script>window.VP = {{data}};</script>", "")
        .replace("<script>{{player}}</script>", &format!("<script type=\"text/plain\" id=\"vp-player\">{PLAYER}</script>\n<script>{REMOTE}</script>"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_remote_page_waits_for_a_package() {
        let p = super::remote_page();
        assert!(p.contains("id=\"vp-player\"") && p.contains("?pkg="));
        assert!(!p.contains("{{"), "all placeholders in the template are filled");
        assert!(!super::PLAYER.contains("</script"), "player.js must not close the <script> that holds it");
    }

    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(super::b64(b""), "");
        assert_eq!(super::b64(b"f"), "Zg==");
        assert_eq!(super::b64(b"fo"), "Zm8=");
        assert_eq!(super::b64(b"foobar"), "Zm9vYmFy");
    }
}
