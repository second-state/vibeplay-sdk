//! The songs, all our own work. The melody is on Square1, the harmony (off-beat) on Square2, the bass on Triangle
//! and the drums on Noise.
//! A bar has 8 steps (the Rooftops song has 12, so it feels like three beats). When there is little time left, each
//! step is two frames shorter (one frame in the boss song), so the song sounds a little faster.

use crate::art::Theme;
use vibeplay::full::{Channel, Song, Track};

fn tr(ch: Channel, vol: u32, s: &str) -> Track {
    Track::parse(ch, vol, s).expect("the song text has an error")
}

fn song(fps: u32, looped: bool, lead: &str, harm: &str, bass: &str, drum: &str) -> Song {
    let mut t = vec![tr(Channel::Square1, 38, lead), tr(Channel::Triangle, 60, bass)];
    if !harm.is_empty() {
        t.push(tr(Channel::Square2, 18, harm));
    }
    if !drum.is_empty() {
        t.push(tr(Channel::Noise, 14, drum));
    }
    Song::new(fps, looped, t)
}

/// The song of this level.
pub fn level(theme: Theme, hurry: bool) -> Song {
    let f = |n: u32| if hurry { n - 2 } else { n };
    match theme {
        // The street in the morning: a major key with a bouncy melody.
        Theme::Street => song(
            f(8),
            true,
            "E5 r G5 E5 C5 r D5 E5 F5 r A5 F5 D5 r E5 F5 G5 r C6 G5 E5 r F5 G5 A5 G5 F5 E5 D5:2 r:2 \
             E5 r G5 E5 C5 r D5 E5 F5 r A5 C6 B5 A5 G5 F5 E5 G5 C6:2 B5 G5 A5 B5 C6:4 r:4",
            "r E4 r G4 r E4 r G4 r F4 r A4 r F4 r A4 r E4 r G4 r E4 r G4 r D4 r G4 r B3 r D4 \
             r E4 r G4 r E4 r G4 r F4 r A4 r D4 r B3 r E4 r G4 r D4 r F4 r E4 r G4 E4:4",
            "C3 r G3 r C3 r G3 r F2 r C3 r F2 r C3 r C3 r G3 r E3 r G3 r G2 r D3 r G2 r B2 r \
             C3 r G3 r C3 r G3 r F2 r C3 r D3 r G2 r C3 r E3 r G2 r G2 B2 C3 r G2 r C3:4",
            "C9 r C8 r C9 r C8 r C9 r C8 r C9 r C8 r C9 r C8 r C9 r C8 r C9 r C8 r C9 C9 C8 r \
             C9 r C8 r C9 r C8 r C9 r C8 r C9 r C8 r C9 r C8 r C9 r C8 r C9 r C8 r C8 C8 C8 r",
        ),
        // The sewers: a minor key with slow, careful steps.
        Theme::Sewer => song(
            f(9),
            true,
            "A4 r C5 r E5 r D5 C5 B4 r D5 r G4:2 r:2 A4 r C5 r E5 r F5 E5 D5 C5 B4 G#4 A4:2 r:2",
            "",
            "A2 r A2 r A2 r E2 r G2 r G2 r G2 r D2 r F2 r F2 r F2 r C3 r E2 r E2 r E2:2 r:2",
            "C8 r r r C9 r r r C8 r r r C9 r r r C8 r r r C9 r r r C8 r C8 r C9 r r r",
        ),
        // Rooftops at dusk: three beats that sway.
        Theme::Roof => song(
            f(7),
            true,
            "D5:3 F#5 A5:2 D6:3 C#6 B5 A5 G5:3 E5 G5:2 B5:3 A5 G5 F#5 F#5:3 A5 D6:2 F#5:3 E5 F#5 G5 A5:6 E5:3 C#5:3 \
             D5:3 F#5 A5:2 D6:3 E6 D6 C#6 B5:3 G5 B5:2 D6:3 C#6 B5 A5 G5:3 F#5 E5:2 A5:3 G5 F#5 E5 D5:9 r:3",
            "r:3 F#4:3 r:3 F#4:3 r:3 G4:3 r:3 G4:3 r:3 F#4:3 r:3 F#4:3 r:3 E4:3 r:3 E4:3 \
             r:3 F#4:3 r:3 F#4:3 r:3 G4:3 r:3 G4:3 r:3 E4:3 r:3 C#4:3 r:3 F#4:3 D4:6",
            "D3:3 A3:3 F#3:3 A3:3 G2:3 D3:3 B2:3 D3:3 D3:3 A3:3 F#3:3 A3:3 A2:3 E3:3 C#3:3 E3:3 \
             D3:3 A3:3 F#3:3 A3:3 G2:3 D3:3 B2:3 D3:3 A2:3 E3:3 A2:3 C#3:3 D3:6 D2:6",
            "C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r C8 C9 r r \
             C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 r r C9 r r C8 C8 C8 C8 r r",
        ),
        // The harbor and the rooftops at night: a minor key, a little tense.
        Theme::Harbor | Theme::NightRoof => song(
            f(8),
            true,
            "E5 r G5 r B5 A5 G5 r F#5 r A5 r D5:2 r:2 E5 r G5 r B5 C6 B5 A5 G5 F#5 E5 D#5 E5:2 r:2 \
             C5 r E5 r G5 F#5 E5 r D5 r F#5 r A5 G5 F#5 r B4 r D#5 r F#5 A5 G5 F#5 E5:4 r:4",
            "r B3 r E4 r B3 r E4 r A3 r D4 r A3 r D4 r B3 r E4 r B3 r E4 r B3 r D#4 r B3 r D#4 \
             r C4 r E4 r C4 r E4 r D4 r F#4 r D4 r F#4 r B3 r D#4 r B3 r D#4 r B3 r E4 B3:4",
            "E2 r B2 r E3 r B2 r D2 r A2 r D3 r A2 r E2 r B2 r E3 r B2 r B1 r F#2 r B2 r F#2 r \
             C2 r G2 r C3 r G2 r D2 r A2 r D3 r A2 r B1 r F#2 r B2 r D#3 r E2 r B2 r E2:4",
            "C9 r C8 C9 r C9 C8 r C9 r C8 C9 r C9 C8 r C9 r C8 C9 r C9 C8 r C9 r C8 C9 C8 C8 C8 r \
             C9 r C8 C9 r C9 C8 r C9 r C8 C9 r C9 C8 r C9 r C8 C9 r C9 C8 r C9 r C8 C9 C8 C8 C8 r",
        ),
        // The clock tower: the bass never stops, like gears that turn.
        Theme::Tower => song(
            f(8),
            true,
            "C5 r C5 Eb5 r C5 G5 r F5 r Eb5 r D5 r Bb4 r C5 r C5 Eb5 r G5 Ab5 r G5 F5 Eb5 D5 C5:2 r:2",
            "",
            "C2 C3 C2 C3 C2 C3 C2 C3 Bb1 Bb2 Bb1 Bb2 Ab1 Ab2 G1 G2 C2 C3 C2 C3 Ab1 Ab2 Ab1 Ab2 G1 G2 G1 G2 C2:2 r:2",
            "C8 r C8 r C9 r r r C8 r C8 r C9 r r r C8 r C8 r C9 r r r C8 r C8 r C9 C9 C9 r",
        ),
    }
}

/// For the fight with the mail thief.
pub fn boss(hurry: bool) -> Song {
    song(
        if hurry { 4 } else { 5 },
        true,
        "C5 D5 Eb5 C5 G5 r G5 r Ab5 G5 F5 Eb5 D5 r B4 r C5 D5 Eb5 C5 G5 r C6 r B5 Ab5 G5 F5 Eb5 D5 C5 r",
        "",
        "C2 r C2 C3 C2 r C2 C3 Ab1 r Ab1 Ab2 G1 r G1 G2 C2 r C2 C3 C2 r C2 C3 Ab1 r Ab1 Ab2 G1 G2 C2 r",
        "C8 C9 C9 C8 C8 C9 C9 C9 C8 C9 C9 C8 C8 C9 C8 C8 C8 C9 C9 C8 C8 C9 C9 C9 C8 C9 C9 C8 C8 C8 C8 r",
    )
}

/// The hero has the gold stamp: fast, and it goes up all the time.
pub fn star() -> Song {
    song(
        5,
        true,
        "C5 E5 G5 C6 D5 F5 A5 D6 E5 G5 B5 E6 F5 A5 C6 F6",
        "",
        "C3 r C3 r D3 r D3 r E3 r E3 r F3 r F3 r",
        "C9 C8 C9 C8 C9 C8 C9 C8 C9 C8 C9 C8 C9 C8 C8 C8",
    )
}

/// The hero dies: it goes down all the time.
pub fn death() -> Song {
    song(7, false, "r:4 E5 D#5 D5 C#5 C5:2 r G4 C4:6", "", "r:4 C3:4 G2:4 C2:6", "")
}

/// The hero goes through the post office door.
pub fn clear() -> Song {
    song(6, false, "C5 E5 G5 C6:2 G5 C6:2 E6:6 r:4", "", "C3:2 G3:2 C4:2 E3:2 G3:2 C3:6 r:4", "")
}

pub fn game_over() -> Song {
    song(9, false, "A4:2 G4:2 F4:2 E4:4 D4:2 E4:2 C4:8", "", "F2:4 C3:4 G2:4 C2:8", "")
}

/// All six levels are done.
pub fn ending() -> Song {
    song(
        7,
        false,
        "G5 E5 C5 E5 G5:2 C6:2 B5 A5 G5 F5 E5:4 F5 G5 A5 F5 E5 D5 C5 D5 E5:2 G5:2 C6:8",
        "",
        "C3:4 E3:4 F3:4 C3:4 F2:4 G2:4 C3:4 G2:4 C3:8",
        "",
    )
}
