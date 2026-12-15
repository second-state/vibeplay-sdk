//! The game Iron Camp: a top-down tank battle. The characters, maps, graphics and sound are all our own work.
//!
//! Drive a small tank and guard the camp. Enemy tanks come from three gates at the top. A stage has twenty of them.
//! Destroy them all to clear the stage. The game is over when a shot hits the camp or when you have no lives left.
//! A shot removes one strip of a brick wall. Steel walls do not break (but full power breaks them). Tanks cannot cross
//! water. Grass hides what is below it. Tanks slide on ice.
//! An enemy tank that flashes red drops a bonus when you hit it: more power, a bomb for the whole field, a shield,
//! steel around the camp, or a clock that stops the enemy tanks.
//! The D-pad drives, A or B fires, START starts and pauses the game.
//!
//! The field is 160x160 (20x20 cells of 8 pixels). The 80 pixels on the right are the score panel. The code keeps brick
//! walls as small pieces of 4 pixels. One shot removes a strip 16 pixels wide and 4 pixels deep.
//! There is only player 1 now. The start point, lives and score of player 2 have a place already (`players`). We will
//! add player 2 when the system supports a second gamepad.

mod levels;

use vibeplay::FONT;
use levels::{LEVELS, MIXES};
use vibeplay::full::{key, lang, tone, tone_wav, Channel, Frame, Keys, Lang, Music, Song, Sprite, Track, W};
use std::sync::Mutex;

/// The size of the field (pixels).
const FIELD: i32 = 160;
/// One cell is 8 pixels. The field has 20x20 cells.
const CELL: i32 = 8;
const CELLS: usize = 20;
/// One small piece of brick wall is 4 pixels. The field has 40x40 pieces.
const MINI: i32 = 4;
const MINIS: usize = 40;
/// The fraction for speeds and positions: 16 units are one pixel.
const SUB: i32 = 16;
/// How many enemy tanks a stage has, and the maximum on the field at one time.
#[cfg(test)]
const PER_STAGE: usize = 20;
const MAX_ALIVE: usize = 4;
/// Which enemy tanks flash red and carry a bonus (from 0).
const CARRIERS: [usize; 3] = [3, 10, 17];
/// The position of the camp (top left corner, pixels).
const BASE: (i32, i32) = (72, 144);
/// The three enemy gates, and the start points of player 1 and player 2.
const GATES: [(i32, i32); 3] = [(0, 0), (72, 0), (144, 0)];
const HOMES: [(i32, i32); 2] = [(48, 144), (96, 144)];
/// The cells of the brick ring around the camp.
const RING: [(usize, usize); 8] = [(8, 17), (9, 17), (10, 17), (11, 17), (8, 18), (8, 19), (11, 18), (11, 19)];
/// The save data: the last unlocked stage and the high score.
const SAVE: &str = "progress";

// Palette indexes.
const BG: u8 = 0;
const INK: u8 = 1;
const WHITE: u8 = 2;
const PANEL: u8 = 3;
const PANEL_LO: u8 = 4;
const BRICK: u8 = 5;
const BRICK_HI: u8 = 6;
const MORTAR: u8 = 7;
const STEEL: u8 = 8;
const STEEL_HI: u8 = 9;
const STEEL_LO: u8 = 10;
const WATER: u8 = 11;
const WATER_HI: u8 = 12;
const LEAF: u8 = 13;
const LEAF_HI: u8 = 14;
const LEAF_LO: u8 = 15;
const ICE: u8 = 16;
const ICE_LO: u8 = 17;
const TREAD: u8 = 18;
const TREAD_HI: u8 = 19;
const BARREL: u8 = 20;
const P_MID: u8 = 21;
const P_HI: u8 = 22;
const P_LO: u8 = 23;
const ORANGE: u8 = 24;
const E_MID: u8 = 25;
const E_HI: u8 = 26;
const E_LO: u8 = 27;
const RED: u8 = 28;
const R_HI: u8 = 29;
const R_LO: u8 = 30;
const GOLD: u8 = 31;
const V_MID: u8 = 32;
const V_HI: u8 = 33;
const V_LO: u8 = 34;
const Y_MID: u8 = 35;
const Y_HI: u8 = 36;
const Y_LO: u8 = 37;
const CANVAS: u8 = 38;
const CANVAS_LO: u8 = 39;
const FIRE: u8 = 40;
const GRAY: u8 = 41;
const SKYBLUE: u8 = 42;

const PALETTE: [(u8, [u8; 3]); 43] = [
    (BG, [0x12, 0x12, 0x1a]),
    (INK, [0x08, 0x08, 0x0c]),
    (WHITE, [0xf4, 0xf4, 0xf0]),
    (PANEL, [0x6c, 0x6c, 0x74]),
    (PANEL_LO, [0x48, 0x48, 0x50]),
    (BRICK, [0xa8, 0x4c, 0x24]),
    (BRICK_HI, [0xd8, 0x80, 0x48]),
    (MORTAR, [0x5c, 0x2c, 0x18]),
    (STEEL, [0xa0, 0xa4, 0xb4]),
    (STEEL_HI, [0xe0, 0xe4, 0xf0]),
    (STEEL_LO, [0x58, 0x5c, 0x6c]),
    (WATER, [0x24, 0x54, 0xc4]),
    (WATER_HI, [0x6c, 0xa4, 0xf4]),
    (LEAF, [0x2c, 0x8c, 0x34]),
    (LEAF_HI, [0x74, 0xc8, 0x44]),
    (LEAF_LO, [0x14, 0x50, 0x20]),
    (ICE, [0xd0, 0xe8, 0xf4]),
    (ICE_LO, [0x94, 0xbc, 0xd4]),
    (TREAD, [0x2c, 0x2c, 0x30]),
    (TREAD_HI, [0x70, 0x70, 0x74]),
    (BARREL, [0x50, 0x50, 0x58]),
    (P_MID, [0x5c, 0x9c, 0x3c]),
    (P_HI, [0xa4, 0xd4, 0x68]),
    (P_LO, [0x34, 0x60, 0x24]),
    (ORANGE, [0xf0, 0x90, 0x28]),
    (E_MID, [0xa8, 0xa8, 0xa0]),
    (E_HI, [0xe0, 0xe0, 0xd8]),
    (E_LO, [0x64, 0x64, 0x60]),
    (RED, [0xd8, 0x30, 0x30]),
    (R_HI, [0xff, 0x88, 0x78]),
    (R_LO, [0x80, 0x18, 0x18]),
    (GOLD, [0xff, 0xd8, 0x40]),
    (V_MID, [0x8c, 0x5c, 0xc8]),
    (V_HI, [0xc4, 0x9c, 0xf0]),
    (V_LO, [0x50, 0x30, 0x7c]),
    (Y_MID, [0xd8, 0xb0, 0x30]),
    (Y_HI, [0xff, 0xe8, 0x88]),
    (Y_LO, [0x8c, 0x68, 0x10]),
    (CANVAS, [0xe8, 0xd4, 0x9c]),
    (CANVAS_LO, [0xa8, 0x8c, 0x58]),
    (FIRE, [0xff, 0x6c, 0x20]),
    (GRAY, [0x9c, 0x9c, 0xa4]),
    (SKYBLUE, [0x78, 0xc8, 0xf0]),
];

// These four indexes in the tank art are placeholders. The draw code replaces them with the colors of the tank kind.
const T_BODY: u8 = 250;
const T_HI: u8 = 251;
const T_LO: u8 = 252;
const T_ACC: u8 = 253;
const TANK_KEYS: [(char, u8); 8] = [('t', TREAD), ('T', TREAD_HI), ('g', BARREL), ('k', INK), ('b', T_BODY), ('h', T_HI), ('d', T_LO), ('c', T_ACC)];

/// The player 1 tank: a round turret, an armor plate in front, orange edges.
const ART_PLAYER: [&str; 16] = [
    ".......gg.......",
    ".......gg.......",
    "tt.....gg.....tt",
    "TTbbbbbggbbbbbTT",
    "tthhhbbggbbdddtt",
    "TThbbckkkkcbbdTT",
    "tthbckhhhhkcbdtt",
    "TThbkhhhhhdkbdTT",
    "tthbkhhhhhdkbdtt",
    "TThbkhhhhddkbdTT",
    "tthbckddddkcbdtt",
    "TThbbckkkkcbbdTT",
    "tthbbbbbbbbbbdtt",
    "TTddddddddddddTT",
    "tt............tt",
    "TT............TT",
];
/// The basic enemy tank: a square body and a round turret.
const ART_BASIC: [&str; 16] = [
    ".......gg.......",
    ".......gg.......",
    "tt.....gg.....tt",
    "TT.....gg.....TT",
    "ttbbbbbggbbbbbtt",
    "TTbhhhhggddddbTT",
    "ttbhhkkkkkkddbtt",
    "TTbhkhhhhhdkdbTT",
    "ttbhkhhhhhdkdbtt",
    "TTbhkhhhhddkdbTT",
    "ttbhkddddddkdbtt",
    "TTbhhkkkkkkddbTT",
    "ttbddddddddddbtt",
    "TTbbbbbbbbbbbbTT",
    "tt............tt",
    "TT............TT",
];
/// The fast tank: a pointed front and a narrow body.
const ART_FAST: [&str; 16] = [
    "................",
    ".......gg.......",
    ".......gg.......",
    "tt.....gg.....tt",
    "TT....bggb....TT",
    "tt...bhggdb...tt",
    "TT..bhhkkddb..TT",
    "tt.bhhkhhkddb.tt",
    "TTbhhkhhhhkddbTT",
    "ttbhhkhhhdkddbtt",
    "TTbhhhkddkdddbTT",
    "ttbhhhhkkddddbtt",
    "TTbbbbbbbbbbbbTT",
    "tt.cc......cc.tt",
    "TT............TT",
    "................",
];
/// The power tank: a thick barrel, a square turret and fast shots.
const ART_POWER: [&str; 16] = [
    "......gggg......",
    "......gggg......",
    "tt....gggg....tt",
    "TT....gggg....TT",
    "ttbbbbggggbbbbtt",
    "TTbhhkkkkkkddbTT",
    "ttbhhkhhhhkddbtt",
    "TTbhhkhcchkddbTT",
    "ttbhhkhcchkddbtt",
    "TTbhhkhhhdkddbTT",
    "ttbhhkkkkkkddbtt",
    "TTbhhhhhhddddbTT",
    "ttbddddddddddbtt",
    "TTbbbbbbbbbbbbTT",
    "tt............tt",
    "TT............TT",
];
/// The armor tank: wide tracks and steel plates on the body. It takes four hits.
const ART_ARMOR: [&str; 16] = [
    ".......gg.......",
    ".......gg.......",
    "tttt...gg...tttt",
    "TTTTbbbggbbbTTTT",
    "ttttbhhggddbtttt",
    "TTTTkkkkkkkkTTTT",
    "ttttbhckkcdbtttt",
    "TTTTbhkhhkdbTTTT",
    "ttttbhkhhkdbtttt",
    "TTTTbhckkcdbTTTT",
    "ttttkkkkkkkktttt",
    "TTTTbhhhhddbTTTT",
    "ttttbddddddbtttt",
    "TTTTbbbbbbbbTTTT",
    "tttt........tttt",
    "TTTT........TTTT",
];

const ART_BRICK: [&str; 8] = ["hbbmhbbb", "bbbmbbbb", "bddmbddd", "mmmmmmmm", "bbhbbbmh", "bbbbbbmb", "dddbddmd", "mmmmmmmm"];
const ART_STEEL: [&str; 8] = ["wwwwwwwd", "wssssssd", "wswwwddd", "wswssdsd", "wswssdsd", "wsdddssd", "wssssssd", "dddddddd"];
const ART_WATER: [[&str; 8]; 2] = [
    ["bbbbbbbb", "bwwbbbbb", "wbbwbbbb", "bbbbbbbb", "bbbbbwwb", "bbbbwbbw", "bbbbbbbb", "bbbbbbbb"],
    ["bbbbbbbb", "bbbbbwwb", "bbbbwbbw", "bbbbbbbb", "bwwbbbbb", "wbbwbbbb", "bbbbbbbb", "bbbbbbbb"],
];
const ART_GRASS: [&str; 8] = ["lgLglgLg", "gLgglLgl", "Lglgg.gL", "glLgLglg", "gLg.gLgL", "LglgglLg", "glgLgLgl", "gLglLggL"];
const ART_ICE: [&str; 8] = ["iiiiiiil", "iiiiilii", "iiiilii.", "iiiliiii", "iilii.ii", "ilii.iii", "liiiiiii", "iiiiiiii"];

/// The camp: a tent with a flag on top.
const ART_CAMP: [&str; 16] = [
    ".......kr.......",
    ".......krrrr....",
    ".......krrr.....",
    ".......k........",
    ".......k........",
    "......ccc.......",
    ".....cccCc......",
    "....cccccCc.....",
    "...cccc.ccCc....",
    "..cccc...ccCc...",
    "..ccc.kkk.cCc...",
    ".ccc..kkk..cCc..",
    ".cc...kkk...cCc.",
    "ccccccccccccccCc",
    "kkkkkkkkkkkkkkkk",
    "................",
];
/// The camp after a hit: the tent and the flag are down.
const ART_RUIN: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "........k.......",
    ".rrr...k........",
    ".rrrkkk.........",
    "..kk..ccC.......",
    "....cCcccCccc...",
    "..cCccgcccgcCc..",
    "kkkkkkkkkkkkkkkk",
    "................",
];

/// The bonuses, 16x16, with a frame.
const ART_BONUS: [[&str; 16]; 5] = [
    // More power: an arrow that points up
    [
        "kkkkkkkkkkkkkkkk",
        "kwwwwwwwwwwwwwwk",
        "kw.....yy.....wk",
        "kw....yyyy....wk",
        "kw...yyyyyy...wk",
        "kw..yyyyyyyy..wk",
        "kw.yyyyyyyyyy.wk",
        "kw....yyyy....wk",
        "kw....yyyy....wk",
        "kw....yyyy....wk",
        "kw....yyyy....wk",
        "kw....oooo....wk",
        "kw....oooo....wk",
        "kw............wk",
        "kwwwwwwwwwwwwwwk",
        "kkkkkkkkkkkkkkkk",
    ],
    // Bomb for the whole field: a bomb
    [
        "kkkkkkkkkkkkkkkk",
        "kwwwwwwwwwwwwwwk",
        "kw.........oy.wk",
        "kw........o...wk",
        "kw.....kkko...wk",
        "kw....kkkkk...wk",
        "kw...kkkkkkk..wk",
        "kw..kkwkkkkkk.wk",
        "kw..kwkkkkkkk.wk",
        "kw..kkkkkkkkk.wk",
        "kw..kkkkkkkkk.wk",
        "kw...kkkkkkk..wk",
        "kw....kkkkk...wk",
        "kw............wk",
        "kwwwwwwwwwwwwwwk",
        "kkkkkkkkkkkkkkkk",
    ],
    // Shield: a shield
    [
        "kkkkkkkkkkkkkkkk",
        "kwwwwwwwwwwwwwwk",
        "kw..ssssssss..wk",
        "kw..sbbbbbbs..wk",
        "kw..sbbyybbs..wk",
        "kw..sbyyyybs..wk",
        "kw..sbbyybbs..wk",
        "kw..sbbyybbs..wk",
        "kw..sbbbbbbs..wk",
        "kw...sbbbbs...wk",
        "kw....sbbs....wk",
        "kw.....ss.....wk",
        "kw............wk",
        "kw............wk",
        "kwwwwwwwwwwwwwwk",
        "kkkkkkkkkkkkkkkk",
    ],
    // Steel around the camp: a shovel in a steel wall
    [
        "kkkkkkkkkkkkkkkk",
        "kwwwwwwwwwwwwwwk",
        "kw......oo....wk",
        "kw......oo....wk",
        "kw......oo....wk",
        "kw.....ssss...wk",
        "kw.....ssss...wk",
        "kw......ss....wk",
        "kw..SSSSSSSSS.wk",
        "kw..SsssSsssS.wk",
        "kw..SSSSSSSSS.wk",
        "kw..SsssSsssS.wk",
        "kw..SSSSSSSSS.wk",
        "kw............wk",
        "kwwwwwwwwwwwwwwk",
        "kkkkkkkkkkkkkkkk",
    ],
    // Stop the enemy tanks: a clock
    [
        "kkkkkkkkkkkkkkkk",
        "kwwwwwwwwwwwwwwk",
        "kw....yyyy....wk",
        "kw..yywwwwyy..wk",
        "kw.ywwwkwwwwy.wk",
        "kw.ywwwkwwwwy.wk",
        "kwywwwwkwwwwwywk",
        "kwywwwwkkkkwwywk",
        "kwywwwwwwwwwwywk",
        "kw.ywwwwwwwwy.wk",
        "kw.ywwwwwwwwy.wk",
        "kw..yywwwwyy..wk",
        "kw....yyyy....wk",
        "kw............wk",
        "kwwwwwwwwwwwwwwk",
        "kkkkkkkkkkkkkkkk",
    ],
];

/// The light that flashes where a tank appears: four frames, from small to large.
const ART_SPARK: [[&str; 9]; 4] = [
    [".........", ".........", ".........", "....w....", "...www...", "....w....", ".........", ".........", "........."],
    [".........", ".........", "....w....", "....w....", "..wwwww..", "....w....", "....w....", ".........", "........."],
    ["....w....", "....w....", ".w..w..w.", "...www...", "wwwwwwwww", "...www...", ".w..w..w.", "....w....", "....w...."],
    ["w...w...w", ".w..w..w.", "..w.w.w..", "...www...", "wwwwwwwww", "...www...", "..w.w.w..", ".w..w..w.", "w...w...w"],
];
/// The explosion: three frames, larger each time. The large explosion also uses frames at twice the size.
const ART_BOOM: [[&str; 16]; 3] = [
    [
        "................",
        "................",
        "................",
        "................",
        "......w..w......",
        ".....wyyyyw.....",
        "......yooy......",
        ".....yoffoy.....",
        ".....yoffoy.....",
        "......yooy......",
        ".....wyyyyw.....",
        "......w..w......",
        "................",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        "..w.....w....w..",
        "...y..yyyy..y...",
        "....yyooooyy....",
        "..yyoooffoooyy..",
        "..yooffffffooy..",
        ".yooffwwwwffooy.",
        ".yoffwwwwwwffoy.",
        ".yoffwwwwwwffoy.",
        ".yooffwwwwffooy.",
        "..yooffffffooy..",
        "..yyoooffoooyy..",
        "....yyooooyy....",
        "...y..yyyy..y...",
        "..w....w.....w..",
        "................",
    ],
    [
        "...y........y...",
        ".y...yyyyyy...y.",
        "....yoooooooy...",
        "..yyoffffffooyy.",
        ".yooffwwwwffffoy",
        ".yoffww..wwwffoy",
        "yoofw......wfooy",
        "yofw........wfoy",
        "yofw........wfoy",
        "yoofw......wfooy",
        ".yoffww..wwwffoy",
        ".yooffwwwwffffoy",
        "..yyoffffffooyy.",
        "....yoooooooy...",
        ".y...yyyyyy...y.",
        "...y........y...",
    ],
];
const BOOM_KEYS: [(char, u8); 4] = [('w', WHITE), ('y', GOLD), ('o', ORANGE), ('f', FIRE)];
/// The shield: a ring of flashing dots around the tank. The two frames alternate.
const ART_SHIELD: [[&str; 16]; 2] = [
    [
        "w.w.w.w.w.w.w.w.",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        ".w.w.w.w.w.w.w.w",
    ],
    [
        ".w.w.w.w.w.w.w.w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w...............",
        "...............w",
        "w.w.w.w.w.w.w.w.",
    ],
];
const ART_SHOT: [&str; 4] = [".ww.", "wyyw", "wyyw", ".ww."];
/// The small tank on the score panel (enemy tanks left, lives left) and the flag (the stage number).
const ART_ICON: [&str; 7] = ["...g...", "t.bgb.t", "tbbbbbt", "tbhkdbt", "tbbbbbt", "tbbbbbt", "t.....t"];
const ART_FLAG: [&str; 10] = ["k.........", "krrrrrr...", "krrrrrrrr.", "krrrrrrr..", "krrrrrr...", "k.........", "k.........", "k.........", "k.........", "kkk......."];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    fn step(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Right => (1, 0),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
        }
    }
    fn vertical(self) -> bool {
        matches!(self, Dir::Up | Dir::Down)
    }
    fn turns(self) -> usize {
        self as usize
    }
}

/// The kinds of tanks. The speed is in units per frame (16 units are one pixel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Player,
    Basic,
    Fast,
    Power,
    Armor,
}

impl Kind {
    fn speed(self) -> i32 {
        match self {
            Kind::Player => 12,
            Kind::Basic => 6,
            Kind::Fast => 16,
            Kind::Power => 9,
            Kind::Armor => 7,
        }
    }
    fn hp(self) -> u8 {
        if self == Kind::Armor {
            4
        } else {
            1
        }
    }
    fn points(self) -> u32 {
        match self {
            Kind::Player => 0,
            Kind::Basic => 100,
            Kind::Fast => 200,
            Kind::Power => 300,
            Kind::Armor => 400,
        }
    }
    /// The order in the tally: basic, fast, power, armor.
    fn slot(self) -> usize {
        match self {
            Kind::Player | Kind::Basic => 0,
            Kind::Fast => 1,
            Kind::Power => 2,
            Kind::Armor => 3,
        }
    }
    fn art(self) -> &'static [&'static str; 16] {
        match self {
            Kind::Player => &ART_PLAYER,
            Kind::Basic => &ART_BASIC,
            Kind::Fast => &ART_FAST,
            Kind::Power => &ART_POWER,
            Kind::Armor => &ART_ARMOR,
        }
    }
    const ENEMIES: [Kind; 4] = [Kind::Basic, Kind::Fast, Kind::Power, Kind::Armor];
}

/// What a cell contains. Brick walls are separate, in small pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    Open,
    Steel,
    Water,
    Grass,
    Ice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bonus {
    Power,
    Bomb,
    Shield,
    Shovel,
    Clock,
}

const BONUSES: [Bonus; 5] = [Bonus::Power, Bonus::Bomb, Bonus::Shield, Bonus::Shovel, Bonus::Clock];

/// A tank. The position is the top left corner (pixels). `acc` keeps the part that is less than one pixel.
#[derive(Debug, Clone)]
pub struct Tank {
    pub id: u32,
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub dir: Dir,
    acc: i32,
    pub hp: u8,
    /// It flashes red: it drops a bonus when you hit it.
    pub carrier: bool,
    /// The tank is still in its start light: how many more frames. It does not block the way, cannot fire and takes no
    /// hits.
    pub spawn: u32,
    /// How many more frames the shield works.
    pub shield: u32,
    /// Power: 0 normal, 1 fast shots, 2 two shots at one time, 3 shots break steel walls.
    pub level: u8,
    moving: bool,
    anim: u8,
    /// For an enemy tank: how many more frames before it changes direction.
    turn: u32,
    /// For player 1 on ice with no key down: how many more frames it slides.
    slide: u32,
    /// It flashes white after a hit: how many more frames.
    flash: u32,
}

impl Tank {
    fn new(id: u32, kind: Kind, (x, y): (i32, i32)) -> Tank {
        let dir = if kind == Kind::Player { Dir::Up } else { Dir::Down };
        Tank { id, kind, x, y, dir, acc: 0, hp: kind.hp(), carrier: false, spawn: 48, shield: 0, level: 0, moving: false, anim: 0, turn: 60, slide: 0, flash: 0 }
    }
    fn active(&self) -> bool {
        self.spawn == 0
    }
    fn is_player(&self) -> bool {
        self.kind == Kind::Player
    }
}

#[derive(Debug, Clone)]
pub struct Shot {
    pub x: i32,
    pub y: i32,
    pub dir: Dir,
    pub owner: u32,
    pub from_player: bool,
    pub speed: i32,
    /// It can break steel walls (full power).
    pub pierce: bool,
    pub alive: bool,
}

#[derive(Debug, Clone)]
struct Boom {
    x: i32,
    y: i32,
    t: u32,
    big: bool,
}

#[derive(Debug, Clone)]
struct Popup {
    x: i32,
    y: i32,
    text: String,
    t: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Title,
    /// Stage select: up and down change the stage, A starts it.
    Select,
    Play,
    /// The stage is done (or lost): count the score.
    Tally,
    Over,
    AllClear,
}

/// Our own random numbers. Each stage starts from the same seed, so the same key presses always give the same result.
#[derive(Debug, Clone)]
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n.max(1)
    }
}

/// The sprites: each tank kind has four directions with two frames each (the tracks move).
struct Art {
    tanks: Vec<[[Sprite; 2]; 4]>,
    brick: Sprite,
    steel: Sprite,
    water: [Sprite; 2],
    grass: Sprite,
    ice: Sprite,
    camp: Sprite,
    ruin: Sprite,
    bonus: Vec<Sprite>,
    spark: Vec<Sprite>,
    boom: Vec<Sprite>,
    shield: [Sprite; 2],
    shot: Sprite,
    icon: Sprite,
    life: Sprite,
    flag: Sprite,
}

/// Turns a sprite clockwise by 90 degrees (the art points up, and this makes the other directions).
fn rotate(s: &Sprite) -> Sprite {
    // The new width is the old height. The new (x, y) comes from the old (y, height - 1 - x).
    let mut px = vec![0; (s.w * s.h) as usize];
    for y in 0..s.w {
        for x in 0..s.h {
            px[(y * s.h + x) as usize] = s.at(y, s.h - 1 - x);
        }
    }
    Sprite { w: s.h, h: s.w, px }
}

impl Art {
    fn new() -> Art {
        let tank = |rows: &[&str; 16]| -> [[Sprite; 2]; 4] {
            let a = Sprite::art(rows, &TANK_KEYS);
            // The second frame: swap the dark and light parts of the tracks, so they seem to turn.
            let b = a.recolor(&[(TREAD, TREAD_HI), (TREAD_HI, TREAD)]);
            let mut out: Vec<[Sprite; 2]> = Vec::new();
            let (mut a, mut b) = (a, b);
            for _ in 0..4 {
                out.push([a.clone(), b.clone()]);
                a = rotate(&a);
                b = rotate(&b);
            }
            [out[0].clone(), out[1].clone(), out[2].clone(), out[3].clone()]
        };
        let kinds = [Kind::Player, Kind::Basic, Kind::Fast, Kind::Power, Kind::Armor];
        let bonus_keys = [('k', INK), ('w', WHITE), ('y', GOLD), ('o', ORANGE), ('s', STEEL_HI), ('S', STEEL_LO), ('b', SKYBLUE)];
        let water = |i: usize| Sprite::art(&ART_WATER[i], &[('b', WATER), ('w', WATER_HI)]);
        Art {
            tanks: kinds.iter().map(|k| tank(k.art())).collect(),
            brick: Sprite::art(&ART_BRICK, &[('b', BRICK), ('h', BRICK_HI), ('d', MORTAR), ('m', MORTAR)]),
            steel: Sprite::art(&ART_STEEL, &[('w', STEEL_HI), ('s', STEEL), ('d', STEEL_LO)]),
            water: [water(0), water(1)],
            grass: Sprite::art(&ART_GRASS, &[('g', LEAF), ('L', LEAF_HI), ('l', LEAF_LO)]),
            ice: Sprite::art(&ART_ICE, &[('i', ICE), ('l', ICE_LO), ('.', WHITE)]),
            camp: Sprite::art(&ART_CAMP, &[('k', INK), ('r', RED), ('c', CANVAS), ('C', CANVAS_LO)]),
            ruin: Sprite::art(&ART_RUIN, &[('k', INK), ('r', RED), ('c', GRAY), ('C', CANVAS_LO), ('g', PANEL_LO)]),
            bonus: ART_BONUS.iter().map(|r| Sprite::art(r, &bonus_keys)).collect(),
            spark: ART_SPARK.iter().map(|r| Sprite::art(r, &[('w', WHITE)])).collect(),
            boom: ART_BOOM.iter().map(|r| Sprite::art(r, &BOOM_KEYS)).collect(),
            shield: [Sprite::art(&ART_SHIELD[0], &[('w', WHITE)]), Sprite::art(&ART_SHIELD[1], &[('w', SKYBLUE)])],
            shot: Sprite::art(&ART_SHOT, &[('w', WHITE), ('y', GOLD)]),
            icon: Sprite::art(&ART_ICON, &[('t', INK), ('g', INK), ('b', INK), ('h', INK), ('k', PANEL), ('d', INK)]),
            life: Sprite::art(&ART_ICON, &[('t', TREAD), ('g', BARREL), ('b', P_MID), ('h', P_HI), ('k', INK), ('d', P_LO)]),
            flag: Sprite::art(&ART_FLAG, &[('k', INK), ('r', RED)]),
        }
    }
}

/// The colors of the tank body: green for player 1, gray for enemies. The color of the armor tank shows how many hits
/// are left. A tank with a bonus flashes red.
fn tank_colors(t: &Tank, tick: u32) -> [(u8, u8); 4] {
    let set = |b, h, d, c| [(T_BODY, b), (T_HI, h), (T_LO, d), (T_ACC, c)];
    if t.flash > 0 {
        return set(WHITE, WHITE, E_HI, WHITE);
    }
    if t.carrier && (tick / 8).is_multiple_of(2) {
        return set(RED, R_HI, R_LO, GOLD);
    }
    match t.kind {
        Kind::Player => set(P_MID, P_HI, P_LO, ORANGE),
        Kind::Armor => match t.hp {
            4 => set(V_MID, V_HI, V_LO, GOLD),
            3 => set(Y_MID, Y_HI, Y_LO, RED),
            2 => set(P_MID, P_HI, P_LO, GOLD),
            _ => set(E_MID, E_HI, E_LO, RED),
        },
        Kind::Fast => set(E_MID, E_HI, E_LO, ORANGE),
        Kind::Power => set(E_MID, E_HI, E_LO, RED),
        Kind::Basic => set(E_MID, E_HI, E_LO, E_LO),
    }
}

fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// Noise that the game makes itself. It fades out. It is the sound of an explosion. `tenths` is the length in tenths of
/// a second.
fn boom_wav(tenths: u32, seed: u32) -> Vec<u8> {
    let rate = 8000u32;
    let n = (rate * tenths / 10) as usize;
    let mut s = seed;
    let mut data = Vec::with_capacity(n * 2);
    let mut low = 0i32;
    for i in 0..n {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let noise = (s >> 16) as i32 % 0x8000 - 0x4000;
        // A lower rumble: make the noise smoother.
        low = (low * 3 + noise) / 4;
        let fade = (n - i) as i32 * 1000 / n as i32;
        let v = (low * fade / 1000 * 2).clamp(-32768, 32767) as i16;
        data.extend_from_slice(&v.to_le_bytes());
    }
    let mut w = Vec::with_capacity(44 + data.len());
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * 2).to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data.len() as u32).to_le_bytes());
    w.extend_from_slice(&data);
    w
}

/// The short music at the start of a stage: our own fanfare.
fn fanfare() -> Song {
    let lead = Track::parse(Channel::Square1, 50, "G4 C5 E5 G5:2 r E5 F5 A5:2 G5:2 C6:4").unwrap();
    let bass = Track::parse(Channel::Triangle, 60, "C3:2 G2:2 C3:2 F2:2 G2:2 C3:4").unwrap();
    Song::new(6, false, vec![lead, bass])
}

fn game_over_tune() -> Song {
    let lead = Track::parse(Channel::Square1, 50, "E5:2 D5:2 C5:2 A4:2 B4:2 G4:6").unwrap();
    let bass = Track::parse(Channel::Triangle, 60, "A2:4 F2:4 G2:4 C2:4").unwrap();
    Song::new(8, false, vec![lead, bass])
}

fn victory_tune() -> Song {
    let lead = Track::parse(Channel::Square1, 50, "C5 E5 G5 C6 r G5 C6:2 E6 D6 C6 G5 A5:2 B5:2 C6:6").unwrap();
    let bass = Track::parse(Channel::Triangle, 60, "C3:2 G3:2 C3:2 G3:2 F3:2 G3:2 C3:6").unwrap();
    Song::new(6, false, vec![lead, bass])
}

pub struct Game {
    pub keys: Keys,
    pub frame: Frame,
    music: Music,
    art: Art,
    pub mode: Mode,
    timer: u32,
    tick: u32,
    rng: Rng,
    /// The stage number (from 0).
    pub stage: usize,
    /// The last unlocked stage (from 0). It is in the save data.
    pub unlocked: usize,
    pub hi: u32,
    /// The number of players. It is always 1 now.
    players: usize,
    pub score: [u32; 2],
    /// How many lives are left (without the one on the field).
    pub lives: [u32; 2],
    /// How many frames player 1 and player 2 must wait before they come back.
    respawn: [u32; 2],
    /// The score that gives the next life.
    next_life: [u32; 2],
    pub bricks: Vec<[bool; MINIS]>,
    pub ground: [[Ground; CELLS]; CELLS],
    pub base_alive: bool,
    pub tanks: Vec<Tank>,
    pub shots: Vec<Shot>,
    booms: Vec<Boom>,
    popups: Vec<Popup>,
    /// The bonus on the field and its position.
    pub bonus: Option<(Bonus, i32, i32)>,
    /// The enemy tanks that did not come out yet.
    pub queue: Vec<Kind>,
    spawned: usize,
    /// The tanks destroyed in this stage: basic, fast, power, armor.
    pub killed: [u32; 4],
    spawn_timer: u32,
    gate: usize,
    /// How many more frames the enemy tanks stay stopped.
    pub freeze: u32,
    /// How many more frames the ring around the camp stays steel.
    pub shovel: u32,
    ring_steel: bool,
    /// The game is lost: counts the frames from that moment.
    pub over: Option<u32>,
    /// The stage is clear: counts the frames from that moment.
    clear: Option<u32>,
    paused: bool,
    next_id: u32,
    /// Short notes in a queue: the start frame, channel, frequency, milliseconds and volume.
    jingle: Vec<(u32, Channel, u32, u32, u32)>,
    /// The last direction that player 1 pressed. When two directions are down, the later one wins.
    last_dir: Option<Dir>,
    boom_small: Vec<u8>,
    boom_big: Vec<u8>,
}

impl Default for Game {
    fn default() -> Self {
        let mut frame = Frame::default();
        for (i, rgb) in PALETTE {
            frame.palette[i as usize] = rgb;
        }
        let mut g = Game {
            keys: Keys::default(),
            frame,
            music: Music::default(),
            art: Art::new(),
            mode: Mode::Title,
            timer: 0,
            tick: 0,
            rng: Rng(0x2468_ace1),
            stage: 0,
            unlocked: 0,
            hi: 20000,
            players: 1,
            score: [0; 2],
            lives: [2; 2],
            respawn: [0; 2],
            next_life: [20000; 2],
            bricks: vec![[false; MINIS]; MINIS],
            ground: [[Ground::Open; CELLS]; CELLS],
            base_alive: true,
            tanks: Vec::new(),
            shots: Vec::new(),
            booms: Vec::new(),
            popups: Vec::new(),
            bonus: None,
            queue: Vec::new(),
            spawned: 0,
            killed: [0; 4],
            spawn_timer: 0,
            gate: 0,
            freeze: 0,
            shovel: 0,
            ring_steel: false,
            over: None,
            clear: None,
            paused: false,
            next_id: 10,
            jingle: Vec::new(),
            last_dir: None,
            boom_small: boom_wav(3, 0x1357_9bdf),
            boom_big: boom_wav(7, 0x2468_9ace),
        };
        if let Some(b) = vibeplay::load(SAVE) {
            let s = String::from_utf8_lossy(&b);
            let mut it = s.split(',');
            if let Some(u) = it.next().and_then(|v| v.trim().parse::<usize>().ok()) {
                g.unlocked = u.min(LEVELS.len() - 1);
            }
            if let Some(h) = it.next().and_then(|v| v.trim().parse::<u32>().ok()) {
                g.hi = g.hi.max(h);
            }
        }
        g.stage = g.unlocked;
        g
    }
}

impl Game {
    fn save(&self) {
        // If the save fails (no data directory on a development computer), the game continues. The next run starts from
        // the beginning.
        let _ = vibeplay::save(SAVE, format!("{},{}", self.unlocked, self.hi).as_bytes());
    }

    fn sfx(&mut self, ch: Channel, hz: u32, ms: u32, vol: u32) {
        self.music.sfx(ch, hz, ms, vol);
    }

    /// Some notes one after the other, with `gap` frames between them.
    fn arpeggio(&mut self, ch: Channel, notes: &[u32], gap: u32, vol: u32) {
        for (i, hz) in notes.iter().enumerate() {
            self.jingle.push((self.tick + i as u32 * gap, ch, *hz, gap * 1000 / 60 + 20, vol));
        }
    }

    fn run_jingle(&mut self) {
        let now = self.tick;
        let due: Vec<_> = self.jingle.iter().filter(|j| j.0 <= now).cloned().collect();
        self.jingle.retain(|j| j.0 > now);
        for (_, ch, hz, ms, vol) in due {
            self.music.sfx(ch, hz, ms, vol);
        }
    }

    // ---------- Map ----------

    fn set_brick_cell(&mut self, cx: usize, cy: usize, on: bool) {
        for my in cy * 2..cy * 2 + 2 {
            for mx in cx * 2..cx * 2 + 2 {
                self.bricks[my][mx] = on;
            }
        }
    }

    /// Loads the map of stage `i`, then puts the camp and its brick ring on it.
    pub fn load_map(&mut self, i: usize) {
        self.bricks = vec![[false; MINIS]; MINIS];
        self.ground = [[Ground::Open; CELLS]; CELLS];
        for (ty, row) in LEVELS[i].iter().enumerate() {
            for (tx, ch) in row.chars().enumerate() {
                for dy in 0..2 {
                    for dx in 0..2 {
                        let (cx, cy) = (tx * 2 + dx, ty * 2 + dy);
                        let half = match ch {
                            '<' | 'l' => dx == 0,
                            '>' | 'r' => dx == 1,
                            '^' | 't' => dy == 0,
                            'v' | 'b' => dy == 1,
                            _ => true,
                        };
                        if !half {
                            continue;
                        }
                        match ch {
                            '#' | '<' | '>' | '^' | 'v' => self.set_brick_cell(cx, cy, true),
                            '@' | 'l' | 'r' | 't' | 'b' => self.ground[cy][cx] = Ground::Steel,
                            '~' => self.ground[cy][cx] = Ground::Water,
                            '%' => self.ground[cy][cx] = Ground::Grass,
                            '-' => self.ground[cy][cx] = Ground::Ice,
                            _ => {}
                        }
                    }
                }
            }
        }
        // Clear the camp area and put a ring of bricks around it.
        for cy in 17..20 {
            for cx in 8..12 {
                self.ground[cy][cx] = Ground::Open;
                self.set_brick_cell(cx, cy, false);
            }
        }
        for &(cx, cy) in &RING {
            self.set_brick_cell(cx, cy, true);
        }
        self.ring_steel = false;
    }

    /// The ring around the camp: change it to steel walls, or back to full bricks.
    fn set_ring(&mut self, steel: bool) {
        if steel == self.ring_steel {
            return;
        }
        self.ring_steel = steel;
        for &(cx, cy) in &RING {
            if steel {
                self.ground[cy][cx] = Ground::Steel;
                self.set_brick_cell(cx, cy, false);
            } else {
                self.ground[cy][cx] = Ground::Open;
                self.set_brick_cell(cx, cy, true);
            }
        }
    }

    fn ground_at(&self, x: i32, y: i32) -> Ground {
        if !(0..FIELD).contains(&x) || !(0..FIELD).contains(&y) {
            return Ground::Steel;
        }
        self.ground[(y / CELL) as usize][(x / CELL) as usize]
    }

    /// A tank cannot go into this area: it is out of the field, has bricks, steel or water, or is the camp.
    pub fn blocked(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        if x < 0 || y < 0 || x + w > FIELD || y + h > FIELD {
            return true;
        }
        for my in y / MINI..=(y + h - 1) / MINI {
            for mx in x / MINI..=(x + w - 1) / MINI {
                if self.bricks[my as usize][mx as usize] {
                    return true;
                }
            }
        }
        for cy in y / CELL..=(y + h - 1) / CELL {
            for cx in x / CELL..=(x + w - 1) / CELL {
                if matches!(self.ground[cy as usize][cx as usize], Ground::Steel | Ground::Water) {
                    return true;
                }
            }
        }
        overlap((x, y, w, h), (BASE.0, BASE.1, 16, 16))
    }

    // ---------- Start a game ----------

    fn start_stage(&mut self) {
        self.mode = Mode::Play;
        self.timer = 0;
        self.load_map(self.stage);
        self.rng = Rng(0x2468_ace1 ^ (self.stage as u32).wrapping_mul(0x9e37_79b9));
        // Set the order of the twenty tanks: add each kind by its count, then shuffle.
        let mix = MIXES[self.stage];
        let mut q: Vec<Kind> = Vec::new();
        for (k, n) in Kind::ENEMIES.iter().zip(mix) {
            q.extend(std::iter::repeat_n(*k, n as usize));
        }
        for i in (1..q.len()).rev() {
            let j = self.rng.below(i as u32 + 1) as usize;
            q.swap(i, j);
        }
        // `pop` takes from the end, so reverse the list. Then `pop` gives the first tank first.
        q.reverse();
        self.queue = q;
        self.spawned = 0;
        self.killed = [0; 4];
        self.spawn_timer = 30;
        self.gate = 1;
        self.tanks.clear();
        self.shots.clear();
        self.booms.clear();
        self.popups.clear();
        self.bonus = None;
        self.freeze = 0;
        self.shovel = 0;
        self.over = None;
        self.clear = None;
        self.paused = false;
        self.base_alive = true;
        for p in 0..self.players {
            self.respawn[p] = 0;
            self.spawn_player(p);
        }
        self.music.play(fanfare());
    }

    /// Starts a new game: resets the score, the lives and the power.
    fn new_game(&mut self) {
        self.score = [0; 2];
        self.lives = [2; 2];
        self.next_life = [20000; 2];
        self.start_stage();
    }

    fn spawn_player(&mut self, p: usize) {
        let mut t = Tank::new(p as u32, Kind::Player, HOMES[p]);
        t.shield = 180;
        // Keep the power after a stage is clear: it goes to the next stage.
        if let Some(old) = self.tanks.iter().find(|o| o.id == p as u32) {
            t.level = old.level;
        }
        self.tanks.retain(|o| o.id != p as u32);
        self.tanks.push(t);
    }

    fn player(&self, p: usize) -> Option<&Tank> {
        self.tanks.iter().find(|t| t.id == p as u32)
    }

    fn enemies_alive(&self) -> usize {
        self.tanks.iter().filter(|t| !t.is_player()).count()
    }

    // ---------- One frame ----------

    pub fn step(&mut self) {
        self.tick += 1;
        self.timer += 1;
        self.music.tick();
        self.run_jingle();
        match self.mode {
            Mode::Title => {
                if self.keys.pressed(key::START) || self.keys.pressed(key::A) {
                    self.mode = Mode::Select;
                    self.stage = self.unlocked;
                    self.timer = 0;
                    self.sfx(Channel::Square2, 880, 60, 40);
                }
            }
            Mode::Select => {
                if self.keys.pressed(key::UP) || self.keys.pressed(key::RIGHT) {
                    self.stage = (self.stage + 1).min(self.unlocked);
                    self.sfx(Channel::Square2, 660, 30, 30);
                }
                if self.keys.pressed(key::DOWN) || self.keys.pressed(key::LEFT) {
                    self.stage = self.stage.saturating_sub(1);
                    self.sfx(Channel::Square2, 520, 30, 30);
                }
                if self.keys.pressed(key::B) {
                    self.mode = Mode::Title;
                    self.timer = 0;
                } else if self.keys.pressed(key::A) || self.keys.pressed(key::START) {
                    self.new_game();
                }
            }
            Mode::Play => self.play(),
            Mode::Tally => {
                // The rows appear one by one. After the last row, press A or wait a while.
                let rows = 5;
                if self.timer.is_multiple_of(30) && self.timer / 30 <= rows {
                    self.sfx(Channel::Square2, 1200, 30, 30);
                }
                let done = self.timer > (rows + 1) * 30;
                if done && (self.keys.pressed(key::A) || self.keys.pressed(key::START) || self.timer > (rows + 1) * 30 + 180) {
                    self.after_tally();
                }
            }
            Mode::Over | Mode::AllClear => {
                if self.timer > 60 && (self.keys.pressed(key::A) || self.keys.pressed(key::START)) || self.timer > 360 {
                    self.mode = Mode::Title;
                    self.timer = 0;
                }
            }
        }
        self.draw();
    }

    fn after_tally(&mut self) {
        let best = self.score.iter().copied().max().unwrap_or(0);
        if best > self.hi {
            self.hi = best;
        }
        if self.over.is_some() {
            self.mode = Mode::Over;
            self.timer = 0;
            self.music.play(game_over_tune());
        } else if self.stage + 1 >= LEVELS.len() {
            self.mode = Mode::AllClear;
            self.timer = 0;
            self.music.play(victory_tune());
        } else {
            self.stage += 1;
            self.unlocked = self.unlocked.max(self.stage);
            self.start_stage();
        }
        self.save();
    }

    fn play(&mut self) {
        if self.keys.pressed(key::START) && self.over.is_none() {
            self.paused = !self.paused;
            self.sfx(Channel::Square2, 880, 40, 40);
        }
        if self.paused {
            return;
        }
        self.freeze = self.freeze.saturating_sub(1);
        if self.shovel > 0 {
            self.shovel -= 1;
            // Near the end it flashes: steel and bricks alternate.
            let steel = self.shovel > 0 && (self.shovel > 180 || (self.shovel / 16).is_multiple_of(2));
            self.set_ring(steel);
        }
        self.spawn_enemies();
        for p in 0..self.players {
            self.drive_player(p);
        }
        self.drive_enemies();
        self.move_shots();
        for t in self.tanks.iter_mut() {
            t.spawn = t.spawn.saturating_sub(1);
            t.shield = t.shield.saturating_sub(1);
            t.flash = t.flash.saturating_sub(1);
        }
        self.pick_bonus();
        self.booms.retain_mut(|b| {
            b.t += 1;
            b.t < if b.big { 30 } else { 12 }
        });
        self.popups.retain_mut(|p| {
            p.t += 1;
            p.t < 50
        });
        self.engine();
        // The game is lost: the "GAME OVER" text comes up from below. The tally starts after a while.
        if let Some(t) = self.over.as_mut() {
            *t += 1;
            if *t > 200 {
                self.mode = Mode::Tally;
                self.timer = 0;
            }
            return;
        }
        if self.queue.is_empty() && self.enemies_alive() == 0 {
            let t = self.clear.get_or_insert(0);
            *t += 1;
            if *t > 150 {
                self.mode = Mode::Tally;
                self.timer = 0;
            }
        }
    }

    /// The engine: one low sound to drive and one to stand, on the triangle wave. It is silent during the start
    /// fanfare.
    fn engine(&mut self) {
        if self.music.playing() || !self.tick.is_multiple_of(6) || self.over.is_some() {
            return;
        }
        let Some(p) = self.player(0) else { return };
        let (hz, vol) = if p.moving { (if self.tick.is_multiple_of(12) { 92 } else { 98 }, 34) } else { (if self.tick.is_multiple_of(12) { 55 } else { 58 }, 22) };
        tone(Channel::Triangle, hz, 120, vol);
    }

    fn spawn_enemies(&mut self) {
        self.spawn_timer = self.spawn_timer.saturating_sub(1);
        if self.queue.is_empty() || self.enemies_alive() >= MAX_ALIVE || self.spawn_timer > 0 {
            return;
        }
        // The three gates take turns. If a tank is at the gate, wait for the next frame.
        let at = GATES[self.gate];
        if self.tanks.iter().any(|t| overlap((t.x, t.y, 16, 16), (at.0, at.1, 16, 16))) {
            return;
        }
        let kind = self.queue.pop().unwrap();
        let mut t = Tank::new(self.next_id, kind, at);
        self.next_id += 1;
        t.carrier = CARRIERS.contains(&self.spawned);
        t.turn = 30 + self.rng.below(60);
        self.spawned += 1;
        self.tanks.push(t);
        self.gate = (self.gate + 1) % GATES.len();
        self.spawn_timer = 190u32.saturating_sub(self.stage as u32 * 5).max(60);
    }

    /// Tank `i` tries to move `speed` units in `dir`. On a turn, it aligns to 8 pixels along the old direction, so it
    /// can enter a gap easily. Returns whether it moved.
    fn drive(&mut self, i: usize, dir: Dir, speed: i32) -> bool {
        let t = &self.tanks[i];
        let (mut x, mut y) = (t.x, t.y);
        if dir != t.dir {
            if dir.vertical() != t.dir.vertical() {
                let (sx, sy) = if t.dir.vertical() { (x, (y + 4) / CELL * CELL) } else { ((x + 4) / CELL * CELL, y) };
                if !self.blocked(sx, sy, 16, 16) && !self.tank_in_way(i, sx, sy) {
                    (x, y) = (sx, sy);
                }
            }
            let t = &mut self.tanks[i];
            t.dir = dir;
            t.acc = 0;
        }
        let t = &mut self.tanks[i];
        (t.x, t.y) = (x, y);
        t.acc += speed;
        let mut moved = false;
        let (dx, dy) = dir.step();
        while self.tanks[i].acc >= SUB {
            self.tanks[i].acc -= SUB;
            let (nx, ny) = (self.tanks[i].x + dx, self.tanks[i].y + dy);
            if self.blocked(nx, ny, 16, 16) || self.tank_in_way(i, nx, ny) {
                self.tanks[i].acc = 0;
                break;
            }
            self.tanks[i].x = nx;
            self.tanks[i].y = ny;
            moved = true;
        }
        let t = &mut self.tanks[i];
        t.moving = moved;
        if moved && self.tick.is_multiple_of(4) {
            t.anim ^= 1;
        }
        moved
    }

    /// Another tank blocks (x, y). Tanks that overlap already do not count (this can happen at a start point, and they
    /// must be able to drive apart).
    fn tank_in_way(&self, i: usize, x: i32, y: i32) -> bool {
        let me = &self.tanks[i];
        self.tanks.iter().enumerate().any(|(j, o)| {
            j != i && o.active() && overlap((x, y, 16, 16), (o.x, o.y, 16, 16)) && !overlap((me.x, me.y, 16, 16), (o.x, o.y, 16, 16))
        })
    }

    fn drive_player(&mut self, p: usize) {
        if self.respawn[p] > 0 {
            self.respawn[p] -= 1;
            if self.respawn[p] == 0 && self.over.is_none() {
                self.spawn_player(p);
            }
            return;
        }
        let Some(i) = self.tanks.iter().position(|t| t.id == p as u32) else { return };
        if !self.tanks[i].active() || self.over.is_some() {
            self.tanks[i].moving = false;
            return;
        }
        // Direction: when more than one is down, use the one pressed last.
        let k = &self.keys;
        let all = [(key::UP, Dir::Up), (key::DOWN, Dir::Down), (key::LEFT, Dir::Left), (key::RIGHT, Dir::Right)];
        if let Some(&(_, d)) = all.iter().find(|(b, _)| k.pressed(*b)) {
            self.last_dir = Some(d);
        }
        let held: Vec<Dir> = all.iter().filter(|(b, _)| k.held(*b)).map(|(_, d)| *d).collect();
        let want = match self.last_dir {
            Some(d) if held.contains(&d) => Some(d),
            _ => held.first().copied(),
        };
        let fire = k.pressed(key::A) || k.pressed(key::B);
        let speed = Kind::Player.speed();
        let t = &self.tanks[i];
        let on_ice = self.ground_at(t.x + 8, t.y + 8) == Ground::Ice;
        match want {
            Some(d) => {
                self.drive(i, d, speed);
                self.tanks[i].slide = if on_ice { 28 } else { 0 };
            }
            None if self.tanks[i].slide > 0 => {
                self.tanks[i].slide -= 1;
                let d = self.tanks[i].dir;
                if !self.drive(i, d, speed) {
                    self.tanks[i].slide = 0;
                }
            }
            None => self.tanks[i].moving = false,
        }
        if fire {
            self.fire(i);
        }
    }

    fn drive_enemies(&mut self) {
        let frozen = self.freeze > 0;
        let n = self.tanks.len();
        for i in 0..n {
            if i >= self.tanks.len() {
                break;
            }
            let t = &self.tanks[i];
            if t.is_player() || !t.active() {
                continue;
            }
            if frozen {
                self.tanks[i].moving = false;
                continue;
            }
            let (kind, dir) = (t.kind, t.dir);
            let moved = self.drive(i, dir, kind.speed());
            let t = &mut self.tanks[i];
            t.turn = t.turn.saturating_sub(1);
            if !moved || t.turn == 0 {
                // At a wall, sometimes fire first (to break bricks), then change direction.
                if !moved && self.rng.below(3) == 0 {
                    self.fire(i);
                }
                let d = self.pick_dir(i);
                let turn = 40 + self.rng.below(120);
                let t = &mut self.tanks[i];
                t.dir = d;
                t.turn = turn;
            }
            // Fire from time to time: more often in later stages, and more often for the power tank.
            let rate = 70u32.saturating_sub(self.stage as u32 * 2).max(28) / if kind == Kind::Power { 2 } else { 1 };
            if self.rng.below(rate) == 0 {
                self.fire(i);
            }
        }
    }

    /// Picks a new direction for an enemy tank. In later stages it goes to the camp or to player 1 more often. At other
    /// times it mostly goes down.
    fn pick_dir(&mut self, i: usize) -> Dir {
        let (x, y) = (self.tanks[i].x, self.tanks[i].y);
        let aim = 20 + self.stage as u32 * 2;
        if self.rng.below(100) < aim {
            let chase = self.rng.below(3) == 0;
            let (tx, ty) = match self.player(0) {
                Some(p) if chase => (p.x, p.y),
                _ => BASE,
            };
            let (dx, dy) = (tx - x, ty - y);
            return if dx.abs() > dy.abs() && self.rng.below(2) == 0 {
                if dx > 0 {
                    Dir::Right
                } else {
                    Dir::Left
                }
            } else if dy > 0 {
                Dir::Down
            } else {
                Dir::Up
            };
        }
        match self.rng.below(9) {
            0..=3 => Dir::Down,
            4..=5 => Dir::Left,
            6..=7 => Dir::Right,
            _ => Dir::Up,
        }
    }

    /// Tank `i` fires. Player 1 can have two shots in the air at power 2 or more. All other tanks can have one.
    fn fire(&mut self, i: usize) {
        let t = &self.tanks[i];
        if !t.active() {
            return;
        }
        let max = if t.is_player() && t.level >= 2 { 2 } else { 1 };
        if self.shots.iter().filter(|s| s.owner == t.id && s.alive).count() >= max {
            return;
        }
        let (dx, dy) = t.dir.step();
        let fast = (t.is_player() && t.level >= 1) || t.kind == Kind::Power;
        let s = Shot {
            x: t.x + 6 + dx * 6,
            y: t.y + 6 + dy * 6,
            dir: t.dir,
            owner: t.id,
            from_player: t.is_player(),
            speed: if fast { 5 } else { 3 },
            pierce: t.is_player() && t.level >= 3,
            alive: true,
        };
        let player = t.is_player();
        self.shots.push(s);
        if player {
            self.sfx(Channel::Square2, 523, 40, 40);
        }
    }

    fn move_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        for s in shots.iter_mut() {
            let (dx, dy) = s.dir.step();
            for _ in 0..s.speed {
                if !s.alive {
                    break;
                }
                s.x += dx;
                s.y += dy;
                self.hit(s);
            }
        }
        // Two shots meet: if one is from player 1 and one is from an enemy, both disappear.
        for a in 0..shots.len() {
            for b in a + 1..shots.len() {
                if shots[a].alive && shots[b].alive && shots[a].from_player != shots[b].from_player && overlap((shots[a].x - 1, shots[a].y - 1, 6, 6), (shots[b].x, shots[b].y, 4, 4)) {
                    shots[a].alive = false;
                    shots[b].alive = false;
                }
            }
        }
        shots.retain(|s| s.alive);
        // New shots could appear during the move (this does not happen now; we keep this to be safe).
        shots.append(&mut self.shots);
        self.shots = shots;
    }

    /// Checks what a shot hits after it moves one pixel.
    fn hit(&mut self, s: &mut Shot) {
        let rect = (s.x, s.y, 4, 4);
        if s.x < 0 || s.y < 0 || s.x + 4 > FIELD || s.y + 4 > FIELD {
            s.alive = false;
            self.booms.push(Boom { x: s.x + 2, y: s.y + 2, t: 0, big: false });
            if s.from_player {
                self.sfx(Channel::Square2, 1568, 30, 30);
            }
            return;
        }
        if self.base_alive && overlap(rect, (BASE.0, BASE.1, 16, 16)) {
            s.alive = false;
            self.lose_base();
            return;
        }
        if self.wall_in(rect) {
            s.alive = false;
            self.break_wall(s);
            return;
        }
        for i in 0..self.tanks.len() {
            let t = &self.tanks[i];
            if t.id == s.owner || !t.active() || !overlap(rect, (t.x, t.y, 16, 16)) {
                continue;
            }
            if s.from_player && !t.is_player() {
                s.alive = false;
                self.damage(i);
                return;
            }
            if !s.from_player && t.is_player() {
                s.alive = false;
                if t.shield == 0 {
                    self.kill_player(i);
                }
                return;
            }
            // Player 1 hits player 2: in a two-player game this will stop player 2 for a while (not done yet).
            // Enemy shots go through enemy tanks.
        }
    }

    fn wall_in(&self, (x, y, w, h): (i32, i32, i32, i32)) -> bool {
        for my in y / MINI..=(y + h - 1) / MINI {
            for mx in x / MINI..=(x + w - 1) / MINI {
                if self.bricks[my as usize][mx as usize] {
                    return true;
                }
            }
        }
        for cy in y / CELL..=(y + h - 1) / CELL {
            for cx in x / CELL..=(x + w - 1) / CELL {
                if self.ground[cy as usize][cx as usize] == Ground::Steel {
                    return true;
                }
            }
        }
        false
    }

    /// A shot hits a wall: it removes a strip of bricks 16 pixels wide in front of it (the shot is in the middle).
    /// At full power it also removes steel walls.
    fn break_wall(&mut self, s: &Shot) {
        let (cx, cy) = (s.x + 2, s.y + 2);
        let front = match s.dir {
            Dir::Up => s.y,
            Dir::Down => s.y + 3,
            Dir::Left => s.x,
            Dir::Right => s.x + 3,
        };
        let (lo, hi) = if s.dir.vertical() { ((cx - 8).max(0), (cx + 7).min(FIELD - 1)) } else { ((cy - 8).max(0), (cy + 7).min(FIELD - 1)) };
        let depth = if s.pierce { 2 } else { 1 };
        let mut broke = false;
        let mut steel = false;
        for d in 0..depth {
            let line = front / MINI + if matches!(s.dir, Dir::Up | Dir::Left) { -d } else { d };
            if !(0..MINIS as i32).contains(&line) {
                continue;
            }
            for m in lo / MINI..=hi / MINI {
                let (mx, my) = if s.dir.vertical() { (m, line) } else { (line, m) };
                let cell = &mut self.bricks[my as usize][mx as usize];
                if *cell {
                    *cell = false;
                    broke = true;
                }
            }
        }
        let cline = front / CELL;
        for c in lo / CELL..=hi / CELL {
            let (gx, gy) = if s.dir.vertical() { (c, cline) } else { (cline, c) };
            let g = &mut self.ground[gy as usize][gx as usize];
            if *g == Ground::Steel {
                steel = true;
                if s.pierce {
                    *g = Ground::Open;
                    broke = true;
                }
            }
        }
        self.booms.push(Boom { x: cx, y: cy, t: 0, big: false });
        if s.from_player {
            if broke {
                self.sfx(Channel::Noise, 1800, 60, 45);
            } else if steel {
                self.sfx(Channel::Square2, 1568, 30, 30);
            }
        }
    }

    /// A shot from player 1 hits enemy tank `i`.
    fn damage(&mut self, i: usize) {
        let t = &mut self.tanks[i];
        if t.carrier {
            t.carrier = false;
            self.drop_bonus();
        }
        let t = &mut self.tanks[i];
        t.hp = t.hp.saturating_sub(1);
        if t.hp > 0 {
            t.flash = 6;
            self.sfx(Channel::Square2, 300, 40, 40);
            return;
        }
        let t = self.tanks.remove(i);
        self.killed[t.kind.slot()] += 1;
        self.add_score(0, t.kind.points());
        self.booms.push(Boom { x: t.x + 8, y: t.y + 8, t: 0, big: true });
        self.popups.push(Popup { x: t.x + 2, y: t.y + 4, text: t.kind.points().to_string(), t: 0 });
        tone_wav(&self.boom_small);
    }

    fn kill_player(&mut self, i: usize) {
        let t = self.tanks.remove(i);
        let p = t.id as usize;
        self.booms.push(Boom { x: t.x + 8, y: t.y + 8, t: 0, big: true });
        tone_wav(&self.boom_big);
        if self.lives[p] > 0 {
            self.lives[p] -= 1;
            self.respawn[p] = 60;
        } else if (0..self.players).all(|q| self.player(q).is_none() && (self.lives[q] == 0 || q == p)) {
            self.over = Some(0);
        }
    }

    fn lose_base(&mut self) {
        self.base_alive = false;
        self.booms.push(Boom { x: BASE.0 + 8, y: BASE.1 + 8, t: 0, big: true });
        tone_wav(&self.boom_big);
        if self.over.is_none() {
            self.over = Some(0);
        }
    }

    fn add_score(&mut self, p: usize, n: u32) {
        self.score[p] += n;
        if self.score[p] >= self.next_life[p] {
            self.next_life[p] += 20000;
            self.lives[p] += 1;
            self.arpeggio(Channel::Square1, &[1047, 1568, 2093], 5, 45);
        }
    }

    fn drop_bonus(&mut self) {
        let kind = BONUSES[self.rng.below(BONUSES.len() as u32) as usize];
        // Find a place, but not near the camp.
        let mut at = (0, 0);
        for _ in 0..20 {
            let (x, y) = (self.rng.below(19) as i32 * CELL, self.rng.below(17) as i32 * CELL);
            if !overlap((x, y, 16, 16), (56, 128, 48, 32)) {
                at = (x, y);
                break;
            }
        }
        self.bonus = Some((kind, at.0, at.1));
        self.arpeggio(Channel::Square1, &[784, 988, 1175, 1568], 3, 40);
    }

    fn pick_bonus(&mut self) {
        let Some((kind, bx, by)) = self.bonus else { return };
        let Some(i) = self.tanks.iter().position(|t| t.is_player() && t.active() && overlap((t.x, t.y, 16, 16), (bx, by, 16, 16))) else { return };
        self.bonus = None;
        let p = self.tanks[i].id as usize;
        self.apply(kind, i);
        self.add_score(p, 500);
        self.popups.push(Popup { x: bx, y: by + 4, text: "500".into(), t: 0 });
        self.arpeggio(Channel::Square1, &[523, 659, 784, 1047, 1319], 3, 45);
    }

    /// Applies a bonus. `i` is the player tank that took it.
    pub fn apply(&mut self, kind: Bonus, i: usize) {
        match kind {
            Bonus::Power => {
                let t = &mut self.tanks[i];
                t.level = (t.level + 1).min(3);
            }
            Bonus::Bomb => {
                // Destroy all enemy tanks on the field. This gives no score.
                let gone: Vec<Tank> = self.tanks.iter().filter(|t| !t.is_player() && t.active()).cloned().collect();
                self.tanks.retain(|t| t.is_player() || !t.active());
                for t in gone {
                    self.killed[t.kind.slot()] += 1;
                    self.booms.push(Boom { x: t.x + 8, y: t.y + 8, t: 0, big: true });
                }
                tone_wav(&self.boom_big);
            }
            Bonus::Shield => self.tanks[i].shield = 600,
            Bonus::Shovel => {
                self.shovel = 900;
                self.set_ring(true);
            }
            Bonus::Clock => self.freeze = 600,
        }
    }

    // ---------- Draw ----------

    fn draw(&mut self) {
        let f = &mut self.frame;
        f.clear(BG);
        match self.mode {
            Mode::Title => self.draw_title(),
            Mode::Select => self.draw_select(),
            Mode::Play => {
                self.draw_field();
                self.draw_panel();
                if self.paused && (self.tick / 20).is_multiple_of(2) {
                    let f = &mut self.frame;
                    let s = lang().pick("PAUSE", "暂停");
                    let w = FONT.width(s);
                    f.rect(80 - w / 2 - 4, 72, w + 8, 16, INK);
                    f.text(&FONT, 80 - w / 2, 74, s, GOLD);
                }
                if let Some(t) = self.over {
                    // The "GAME OVER" text comes up from the bottom of the field to the middle.
                    let y = (160 - t as i32).max(72);
                    let s = lang().pick("GAME OVER", "游戏结束");
                    let w = FONT.width(s);
                    self.frame.text_outlined(&FONT, 80 - w / 2, y, s, RED, INK);
                }
            }
            Mode::Tally => self.draw_tally(),
            Mode::Over => {
                let big = FONT.sprite(lang().pick("GAME OVER", "游戏结束"), RED).scaled(2);
                let f = &mut self.frame;
                f.blit(&big, (W as i32 - big.w) / 2, 50, false);
                f.text_center(&FONT, 100, &lang().pick(format!("SCORE {}", self.score[0]), format!("得分 {}", self.score[0])), WHITE);
                f.text_center(&FONT, 116, &hi_line(self.hi), GOLD);
            }
            Mode::AllClear => {
                let big = FONT.sprite(lang().pick("ALL CLEAR", "全部守住了"), GOLD).scaled(2);
                let f = &mut self.frame;
                f.blit(&big, (W as i32 - big.w) / 2, 44, false);
                f.text_center(&FONT, 92, lang().pick("All 20 stages cleared", "二十关都打完了"), WHITE);
                f.text_center(&FONT, 110, &lang().pick(format!("SCORE {}", self.score[0]), format!("得分 {}", self.score[0])), WHITE);
                f.text_center(&FONT, 126, &hi_line(self.hi), GOLD);
            }
        }
    }

    /// Draws one small piece of a brick wall (4x4). It uses the matching corner of the brick sprite, so the pattern
    /// fits.
    fn brick_mini(f: &mut Frame, s: &Sprite, mx: usize, my: usize) {
        let (sx, sy) = ((mx as i32 % 2) * MINI, (my as i32 % 2) * MINI);
        let (x, y) = (mx as i32 * MINI, my as i32 * MINI);
        for yy in 0..MINI {
            for xx in 0..MINI {
                let c = s.at(sx + xx, sy + yy);
                if c != 0 {
                    f.set(x + xx, y + yy, c);
                }
            }
        }
    }

    fn draw_field(&mut self) {
        let tick = self.tick;
        let f = &mut self.frame;
        let a = &self.art;
        f.rect(0, 0, FIELD, FIELD, BG);
        for cy in 0..CELLS {
            for cx in 0..CELLS {
                let (x, y) = (cx as i32 * CELL, cy as i32 * CELL);
                match self.ground[cy][cx] {
                    Ground::Steel => f.blit(&a.steel, x, y, false),
                    Ground::Water => f.blit(&a.water[((tick / 32) as usize + cx) % 2], x, y, false),
                    Ground::Ice => f.blit(&a.ice, x, y, false),
                    _ => {}
                }
            }
        }
        for my in 0..MINIS {
            for mx in 0..MINIS {
                if self.bricks[my][mx] {
                    Self::brick_mini(f, &a.brick, mx, my);
                }
            }
        }
        f.blit(if self.base_alive { &a.camp } else { &a.ruin }, BASE.0, BASE.1, false);
        for t in &self.tanks {
            if !t.active() {
                // The start light: the four frames go forward and back.
                let k = [0, 1, 2, 3, 2, 1][((48 - t.spawn) / 4) as usize % 6];
                f.blit(&a.spark[k], t.x + 4, t.y + 4, false);
                continue;
            }
            let k = match t.kind {
                Kind::Player => 0,
                Kind::Basic => 1,
                Kind::Fast => 2,
                Kind::Power => 3,
                Kind::Armor => 4,
            };
            let s = a.tanks[k][t.dir.turns()][t.anim as usize].recolor(&tank_colors(t, tick));
            f.blit(&s, t.x, t.y, false);
            if t.shield > 0 {
                f.blit(&a.shield[((tick / 2) % 2) as usize], t.x, t.y, false);
            }
        }
        for s in &self.shots {
            f.blit(&a.shot, s.x, s.y, false);
        }
        for cy in 0..CELLS {
            for cx in 0..CELLS {
                if self.ground[cy][cx] == Ground::Grass {
                    f.blit(&a.grass, cx as i32 * CELL, cy as i32 * CELL, false);
                }
            }
        }
        if let Some((kind, x, y)) = self.bonus {
            if !(tick / 12).is_multiple_of(3) {
                let i = BONUSES.iter().position(|b| *b == kind).unwrap();
                f.blit(&a.bonus[i], x, y, false);
            }
        }
        for b in &self.booms {
            if b.big {
                let k = (b.t / 6).min(4) as usize;
                let (s, scale) = match k {
                    0 => (&a.boom[0], 1),
                    1 => (&a.boom[1], 1),
                    2 | 3 => (&a.boom[2], 2),
                    _ => (&a.boom[1], 2),
                };
                if scale == 1 {
                    f.blit(s, b.x - 8, b.y - 8, false);
                } else {
                    f.blit(&s.scaled(2), b.x - 16, b.y - 16, false);
                }
            } else {
                let k = (b.t / 4).min(2) as usize;
                let s = if k == 1 { &a.boom[1] } else { &a.boom[0] };
                f.blit(s, b.x - 8, b.y - 8, false);
            }
        }
        for p in &self.popups {
            f.text_outlined(&FONT, p.x, p.y - (p.t / 6) as i32, &p.text, WHITE, INK);
        }
    }

    /// The score panel on the right: enemy tanks left, lives left, power, stage number and score.
    fn draw_panel(&mut self) {
        let level = self.player(0).map(|p| p.level).unwrap_or(0);
        let f = &mut self.frame;
        let a = &self.art;
        let x0 = FIELD;
        f.rect(x0, 0, W as i32 - x0, 160, PANEL);
        f.rect(x0, 0, 1, 160, PANEL_LO);
        // The enemy tanks that did not come out yet, in four columns.
        for i in 0..self.queue.len() {
            let (cx, cy) = (x0 + 10 + (i as i32 % 4) * 9, 6 + (i as i32 / 4) * 9);
            f.blit(&a.icon, cx, cy, false);
        }
        f.text(&FONT, x0 + 8, 56, lang().pick("1P", "一号车"), INK);
        f.blit(&a.life, x0 + 10, 72, false);
        f.text(&FONT, x0 + 22, 69, &format!("×{}", self.lives[0]), INK);
        f.text(&FONT, x0 + 8, 86, lang().pick("PWR", "火力"), INK);
        for k in 0..3 {
            let c = if k < level { GOLD } else { PANEL_LO };
            f.rect(x0 + 36 + k as i32 * 8, 90, 6, 6, c);
        }
        f.blit(&a.flag, x0 + 10, 106, false);
        f.text(&FONT, x0 + 24, 105, &format!("{}", self.stage + 1), INK);
        f.text(&FONT, x0 + 8, 124, lang().pick("SCORE", "分"), INK);
        f.text(&FONT, x0 + 8, 140, &format!("{:06}", self.score[0]), WHITE);
    }

    fn draw_title(&mut self) {
        let tick = self.tick;
        let name = lang().pick("IRON CAMP", "铁壳守营");
        let big = FONT.sprite(name, GOLD).scaled(3);
        let shade = FONT.sprite(name, R_LO).scaled(3);
        let f = &mut self.frame;
        let a = &self.art;
        // Bricks along the bottom. Above them, a player 1 tank and an enemy tank face each other.
        for x in (0..W as i32).step_by(8) {
            f.blit(&a.brick, x, 136, false);
            f.blit(&a.brick, x, 144, false);
            f.blit(&a.brick, x, 152, false);
        }
        let x = (W as i32 - big.w) / 2;
        f.blit(&shade, x + 3, 27, false);
        f.blit(&big, x, 24, false);
        f.text_center(&FONT, 70, lang().pick("Guard the camp. Destroy 20 tanks.", "守住营地，打掉二十辆敌车"), WHITE);
        f.blit(&a.tanks[0][Dir::Right.turns()][(tick / 8 % 2) as usize].recolor(&[(T_BODY, P_MID), (T_HI, P_HI), (T_LO, P_LO), (T_ACC, ORANGE)]), 40, 116, false);
        f.blit(&a.tanks[4][Dir::Left.turns()][(tick / 8 % 2) as usize].recolor(&[(T_BODY, V_MID), (T_HI, V_HI), (T_LO, V_LO), (T_ACC, GOLD)]), 184, 116, false);
        if (tick / 30).is_multiple_of(2) {
            f.text_center(&FONT, 92, lang().pick("PRESS START", "按 START 开始"), GOLD);
        }
        f.text_center(&FONT, 110, &hi_line(self.hi), WHITE);
    }

    fn draw_select(&mut self) {
        let f = &mut self.frame;
        f.rect(0, 0, W as i32, 160, PANEL_LO);
        let title = FONT.sprite(&stage_line(self.stage), WHITE).scaled(2);
        f.blit(&title, (W as i32 - title.w) / 2, 14, false);
        // A small view of the map of this stage: one cell is 3 pixels.
        let (ox, oy) = (90, 50);
        f.rect(ox - 2, oy - 2, 64, 64, INK);
        let lv = LEVELS[self.stage];
        for (ty, row) in lv.iter().enumerate() {
            for (tx, ch) in row.chars().enumerate() {
                let c = match ch {
                    '#' | '<' | '>' | '^' | 'v' => BRICK,
                    '@' | 'l' | 'r' | 't' | 'b' => STEEL,
                    '~' => WATER,
                    '%' => LEAF,
                    '-' => ICE,
                    _ => BG,
                };
                f.rect(ox + tx as i32 * 6, oy + ty as i32 * 6, 6, 6, c);
            }
        }
        f.rect(ox + 27, oy + 54, 6, 6, CANVAS);
        let hint = if self.unlocked > 0 {
            lang().pick("UP/DOWN: STAGE  A: GO  B: BACK", "上下选关　A 开始　B 回去")
        } else {
            lang().pick("A: GO  B: BACK", "A 开始　B 回去")
        };
        f.text_center(&FONT, 124, hint, GOLD);
        let n = self.unlocked + 1;
        f.text_center(&FONT, 140, &lang().pick(format!("REACHED STAGE {n}"), format!("开到第 {n} 关")), WHITE);
    }

    fn draw_tally(&mut self) {
        let f = &mut self.frame;
        let a = &self.art;
        let shown = self.timer / 30;
        f.text_center(&FONT, 6, &stage_line(self.stage), WHITE);
        f.text_center(&FONT, 22, &hi_line(self.hi), GOLD);
        let names = lang().pick(["BASIC", "FAST", "POWER", "ARMOR"], ["普通", "快车", "炮车", "重甲"]);
        let mut total = 0;
        for (r, kind) in Kind::ENEMIES.iter().enumerate() {
            if shown < r as u32 + 1 {
                break;
            }
            let n = self.killed[r];
            total += n;
            let y = 42 + r as i32 * 18;
            let pts = n * kind.points();
            f.text(&FONT, 40, y, &lang().pick(format!("{pts:>5} PTS"), format!("{pts:>5} 分")), WHITE);
            f.text(&FONT, 104, y, &lang().pick(format!("{n:>2} ←"), format!("{n:>2} 辆")), WHITE);
            let s = a.tanks[r + 1][0][0].recolor(&[(T_BODY, E_MID), (T_HI, E_HI), (T_LO, E_LO), (T_ACC, RED)]);
            f.blit(&s, 150, y - 2, false);
            f.text(&FONT, 172, y, names[r], WHITE);
        }
        if shown >= 5 {
            f.rect(40, 116, 160, 1, WHITE);
            // In English, "TOTAL" comes before the number, so the number aligns with the rows above.
            match lang() {
                Lang::En => f.text(&FONT, 68, 122, &format!("TOTAL {total:>2}"), WHITE),
                Lang::Zh => f.text(&FONT, 104, 122, &format!("{total:>2} 辆"), WHITE),
            };
            let sc = self.score[0];
            f.text(&FONT, 40, 140, &lang().pick(format!("1P {sc}"), format!("一号车 {sc}")), GOLD);
        }
    }
}

/// The "STAGE n" line in the system language.
fn stage_line(stage: usize) -> String {
    lang().pick(format!("STAGE {}", stage + 1), format!("第 {} 关", stage + 1))
}

/// The high score line in the system language.
fn hi_line(hi: u32) -> String {
    lang().pick(format!("HI {hi}"), format!("最高 {hi}"))
}

static STATE: Mutex<Option<Game>> = Mutex::new(None);

vibeplay::main!(|app| {
    app.every(|| {
        let mut s = STATE.lock().unwrap();
        let g = s.get_or_insert_with(Game::default);
        g.keys.read();
        g.step();
        g.frame.show();
    });
});

#[cfg(test)]
mod tests;
