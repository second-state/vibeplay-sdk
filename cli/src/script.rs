//! The key script: one entry on each line, "frame keys…" or "start-end keys…". Frames start at 0, and both ends are included. Text after `#` is a comment.
//!
//! ```text
//! 0-29 right     # hold right for the first 30 frames
//! 30 a           # press A at frame 30
//! ```

use crate::pick;
use anyhow::{bail, Context, Result};
use qfull::full::key;

#[derive(Default)]
pub struct Script {
    spans: Vec<(u64, u64, u32)>,
}

impl Script {
    pub fn parse(text: &str) -> Result<Script> {
        let mut spans = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let mut words = line.split_whitespace();
            let at = words.next().unwrap_or("");
            let (a, b) = match at.split_once('-') {
                Some((a, b)) => (a, b),
                None => (at, at),
            };
            let what = || pick(format!("脚本第 {} 行：{line}", n + 1), format!("Script line {}: {line}", n + 1));
            let (a, b): (u64, u64) = (a.parse().with_context(what)?, b.parse().with_context(what)?);
            if b < a {
                bail!(pick(format!("{}：止在起之前", what()), format!("{}: the end frame is before the start frame", what())));
            }
            let mut bits = 0;
            for w in words {
                bits |= key::of(w).with_context(|| pick(format!("{}：不认识的键 {w}", what()), format!("{}: unknown key {w}", what())))?;
            }
            spans.push((a, b, bits));
        }
        Ok(Script { spans })
    }

    /// The keys that are down at frame `frame`.
    pub fn at(&self, frame: u64) -> u32 {
        self.spans.iter().filter(|(a, b, _)| (*a..=*b).contains(&frame)).fold(0, |acc, s| acc | s.2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_and_single_frames_add_up() {
        let s = Script::parse("# a test\n0-2 right\n2 A up # the third frame\n").unwrap();
        assert_eq!(s.at(0), key::RIGHT);
        assert_eq!(s.at(2), key::RIGHT | key::A | key::UP);
        assert_eq!(s.at(3), 0);
        assert!(Script::parse("1 jump").is_err());
        assert!(Script::parse("5-1 a").is_err());
    }
}
