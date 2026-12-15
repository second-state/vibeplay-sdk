//! The time now, for apps that use the time, such as clocks and pets.

/// A local time (in the time zone of the device).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    /// Unix seconds. Use this to find how much time passed: save it, then subtract it the next time the app opens.
    pub unix: i64,
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
    /// 1 to 31.
    pub day: u32,
    /// 0 is Monday, 6 is Sunday.
    pub weekday: u32,
    /// 0 to 23.
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// The time zone offset in seconds. UTC+8 is 28800.
    pub tz_offset: i32,
}

impl Time {
    /// Make a local time from Unix seconds and a time zone offset (seconds). Use it in tests to make a time, for example "23:00 at night" or "8 hours later".
    pub fn at(unix: i64, tz_offset: i32) -> Time {
        let local = unix + tz_offset as i64;
        let days = local.div_euclid(86_400);
        let secs = local.rem_euclid(86_400) as u32;
        // Year, month and day in the Gregorian calendar (civil_from_days by Howard Hinnant).
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + if month <= 2 { 1 } else { 0 }) as i32;
        // 1970-01-01 is a Thursday.
        let weekday = (days + 3).rem_euclid(7) as u32;
        Time { unix, year, month, day, weekday, hour: secs / 3_600, minute: secs / 60 % 60, second: secs % 60, tz_offset }
    }
}

/// The local time `secs` seconds later (in the same time zone).
impl Time {
    pub fn plus(&self, secs: i64) -> Time {
        Time::at(self.unix + secs, self.tz_offset)
    }
}

/// The local time now. On the handheld, it uses the clock and time zone of the handheld. `vibeplay run --time` can set the clock, so that screenshots stay the same.
pub fn now() -> Time {
    let (unix, tz) = qapp::host::now();
    Time::at(unix, tz)
}

#[cfg(test)]
mod tests {
    use super::Time;

    #[test]
    fn dates_and_weekdays() {
        let t = Time::at(0, 0);
        assert_eq!((t.year, t.month, t.day, t.weekday, t.hour), (1970, 1, 1, 3, 0));
        // 2026-11-14 07:30:05 in Tokyo (+9), a Saturday.
        let t = Time::at(1_794_609_005, 9 * 3600);
        assert_eq!((t.year, t.month, t.day, t.weekday, t.hour, t.minute, t.second), (2026, 11, 14, 5, 7, 30, 5));
        // February 29 in a leap year.
        let t = Time::at(1_709_164_800, 0);
        assert_eq!((t.year, t.month, t.day), (2024, 2, 29));
        // The time zone goes back across midnight: January 1, 01:00 UTC is December 31 of the year before at -5.
        let t = Time::at(1_767_229_200, -5 * 3600);
        assert_eq!((t.year, t.month, t.day, t.hour), (2025, 12, 31, 20));
        assert_eq!(t.plus(4 * 3600).day, 1, "4 hours later it is January 1");
    }
}
