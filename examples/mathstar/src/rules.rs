//! The rules for the questions: only math, no drawing and no sound. Tests call these functions directly.

/// How many questions a round has.
pub const ROUND: usize = 10;

/// The level: add and subtract within 10 or within 20, with no negative numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Ten,
    Twenty,
}

impl Level {
    pub const ALL: [Level; 2] = [Level::Ten, Level::Twenty];

    /// The largest number in the questions and answers.
    pub fn max(self) -> u32 {
        match self {
            Level::Ten => 10,
            Level::Twenty => 20,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// One question: `a + b` or `a - b`, with three choices. `right` is the index of the right one (0 left, 1 up, 2 right).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    pub a: u32,
    pub b: u32,
    pub plus: bool,
    pub choices: [u32; 3],
    pub right: usize,
}

impl Question {
    pub fn answer(&self) -> u32 {
        if self.plus {
            self.a + self.b
        } else {
            self.a - self.b
        }
    }

    /// The left side of the equals sign, and the sign: "7 + 5 =".
    pub fn left(&self) -> String {
        format!("{} {} {} =", self.a, if self.plus { '+' } else { '-' }, self.b)
    }
}

/// Our own random numbers (linear congruential). The same seed always gives the same questions.
pub struct Rng(pub u32);

impl Rng {
    /// 0 to n-1.
    pub fn below(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345);
        (self.0 >> 16) % n.max(1)
    }
}

/// The seed of a round: a fixed number, the round number, the level, and the frames that the player waited.
/// The same save data and key presses always give the same questions. Each new round has different questions.
pub fn seed(rounds: u32, level: Level, wait: u32) -> u32 {
    let mut s = 0x5eed_1234u32;
    for v in [rounds, level as u32, wait] {
        s = (s ^ v).wrapping_mul(0x9e37_79b9).rotate_left(13);
    }
    s
}

/// Makes one question.
pub fn question(rng: &mut Rng, level: Level) -> Question {
    let max = level.max();
    // In the "within 20" level, the sum or the first number is above 10, so it differs from "within 10".
    let low = if level == Level::Twenty { 11 } else { 2 };
    let top = rng.below(max - low + 1) + low;
    let plus = rng.below(2) == 0;
    let (a, b) = if plus {
        let a = rng.below(top - 1) + 1;
        (a, top - a)
    } else {
        (top, rng.below(top) + 1)
    };
    let mut q = Question { a, b, plus, choices: [0; 3], right: 0 };
    let ans = q.answer();
    // The wrong choices differ from the right one by 1 to 3. They are never outside 0 to max.
    let mut near: Vec<u32> = (1..=3).flat_map(|d| [ans + d, ans.wrapping_sub(d)]).filter(|&v| v <= max).collect();
    let mut wrong = [0; 2];
    for w in &mut wrong {
        *w = near.remove(rng.below(near.len() as u32) as usize);
    }
    q.right = rng.below(3) as usize;
    let mut it = wrong.into_iter();
    for (i, c) in q.choices.iter_mut().enumerate() {
        *c = if i == q.right { ans } else { it.next().unwrap() };
    }
    q
}

/// Makes one round: ten questions, with no question two times.
pub fn round(rng: &mut Rng, level: Level) -> Vec<Question> {
    let mut qs: Vec<Question> = Vec::with_capacity(ROUND);
    while qs.len() < ROUND {
        let q = question(rng, level);
        if !qs.iter().any(|p| (p.a, p.b, p.plus) == (q.a, q.b, q.plus)) {
            qs.push(q);
        }
    }
    qs
}

/// The new best score after a round with `stars` stars.
pub fn better(best: Option<u8>, stars: u8) -> Option<u8> {
    Some(best.map_or(stars, |b| b.max(stars)))
}
