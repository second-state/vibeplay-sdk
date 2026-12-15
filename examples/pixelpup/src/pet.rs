//! The rules of the dog: hunger, fun, age, and sleep at night. The time is a parameter (Unix seconds), not read here.
//! Thus unit tests can give any time, for example "8 hours later" or "away for three days".

/// Food and fun are stored in thousandths of a point: full is 100 points, which is 100_000.
pub const MAX: i64 = 100_000;
/// How much food goes down each minute (thousandths of a point): 7.5 an hour. A full dog is empty after about 13 hours.
pub const FOOD_PER_MIN: i64 = 125;
/// How much fun goes down each minute: 4.8 points an hour.
pub const FUN_PER_MIN: i64 = 80;
/// The rules count 12 hours away at most. After a trip of some days, the dog is hungry, but its food is not at zero for
/// a long time. A wrong clock also causes no strange results.
pub const CAP: i64 = 12 * 3600;
/// How much food and how much fun one meal adds.
pub const FEED_GAIN: (i64, i64) = (35_000, 3_000);
/// How much fun one walk adds, and how much food it uses.
pub const WALK_GAIN: (i64, i64) = (30_000, 5_000);
/// Below this value, the dog is hungry or bored.
pub const LOW: i64 = 25_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pet {
    /// The time of adoption (Unix seconds). The age comes from it.
    pub born: i64,
    /// The time of the last rule update (Unix seconds). It moves only by full minutes and keeps the remainder for
    /// later. Thus one call each second and one call after a long time give the same result.
    pub last: i64,
    pub food: i64,
    pub fun: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Hungry,
    Bored,
    Happy,
}

impl Pet {
    pub fn new(now: i64) -> Pet {
        Pet { born: now, last: now, food: 80_000, fun: 80_000 }
    }

    /// Catches up from `last` to `now`. Returns how many seconds passed (the real time, before the limit).
    /// If the clock was set back (`now` is before `last`), nothing goes down, and the count starts again from now.
    pub fn catch_up(&mut self, now: i64) -> i64 {
        let gap = now - self.last;
        if gap < 0 {
            self.last = now;
            return 0;
        }
        let mins = gap.min(CAP) / 60;
        self.food = (self.food - mins * FOOD_PER_MIN).max(0);
        self.fun = (self.fun - mins * FUN_PER_MIN).max(0);
        // Time above the limit does not count. Go directly to now.
        self.last = if gap > CAP { now } else { self.last + mins * 60 };
        gap
    }

    pub fn feed(&mut self, now: i64) {
        self.catch_up(now);
        self.food = (self.food + FEED_GAIN.0).min(MAX);
        self.fun = (self.fun + FEED_GAIN.1).min(MAX);
    }

    pub fn walk(&mut self, now: i64) {
        self.catch_up(now);
        self.fun = (self.fun + WALK_GAIN.0).min(MAX);
        self.food = (self.food - WALK_GAIN.1).max(0);
    }

    /// The age in days. The day of adoption is 0.
    pub fn age_days(&self, now: i64) -> i64 {
        ((now - self.born) / 86_400).max(0)
    }

    pub fn mood(&self) -> Mood {
        if self.food < LOW {
            Mood::Hungry
        } else if self.fun < LOW {
            Mood::Bored
        } else {
            Mood::Happy
        }
    }

    /// The save data: "1,adopted,updated to,food,fun". The 1 at the start is the format version.
    pub fn encode(&self) -> String {
        format!("1,{},{},{},{}", self.born, self.last, self.food, self.fun)
    }

    pub fn decode(s: &str) -> Option<Pet> {
        let v: Vec<i64> = s.trim().split(',').map(|x| x.parse().ok()).collect::<Option<_>>()?;
        match v[..] {
            [1, born, last, food, fun] => Some(Pet { born, last, food: food.clamp(0, MAX), fun: fun.clamp(0, MAX) }),
            _ => None,
        }
    }
}

/// The dog sleeps at night (22:00 to 7:00 local time). `hour` is the local hour.
pub fn is_night(hour: u32) -> bool {
    !(7..22).contains(&hour)
}
