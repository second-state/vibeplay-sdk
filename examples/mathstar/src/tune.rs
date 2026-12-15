//! The songs and sound cues, all our own. Melody on square 1, bass on triangle. Square 2 plays the wrong-answer cue.

use vibeplay::full::{Channel, Song, Track};

fn t(ch: Channel, vol: u32, notes: &str) -> Track {
    Track::parse(ch, vol, notes).expect("the song has an error")
}

/// Title: a bouncy tune in a major key, in a loop.
pub fn title() -> Song {
    Song::new(
        8,
        true,
        vec![
            t(Channel::Square1, 22, "C5 E5 G5 E5 F5 A5 G5:2 E5 G5 C6 G5 A5 F5 D5:2 C5 E5 G5 E5 F5 A5 C6:2 B5 G5 D5 F5 E5:2 C5:2"),
            t(Channel::Triangle, 40, "C3:2 G3:2 F3:2 C3:2 C3:2 E3:2 F3:2 G3:2 C3:2 G3:2 F3:2 A3:2 G3:2 G2:2 C3:4"),
        ],
    )
}

/// Right answer: four rising notes.
pub fn right() -> Song {
    Song::new(
        4,
        false,
        vec![t(Channel::Square1, 30, "C5 E5 G5 C6:4"), t(Channel::Triangle, 40, "C4 r G3 C4:4")],
    )
}

/// Wrong answer: two soft low notes that do not scare the child.
pub fn wrong() -> Song {
    Song::new(8, false, vec![t(Channel::Square2, 12, "D3 A2:3")])
}

/// The end of a round. With more stars, the tune is longer and higher.
pub fn done(stars: u8) -> Song {
    let tune = match stars {
        10 => "C5 E5 G5 C6 G5 C6 E6:2 D6 C6 G5 E5 C6:4",
        7..=9 => "C5 E5 G5 C6:2 G5 A5 B5 C6:4",
        _ => "G4 C5 E5 D5 C5 E5 C5:4",
    };
    Song::new(6, false, vec![t(Channel::Square1, 26, tune), t(Channel::Triangle, 40, "C3:2 G3:2 F3:2 G3:2 C3:4")])
}
