//! The time of day in names of files, and for people.

use std::time::{SystemTime, UNIX_EPOCH};

pub fn seconds_since_1970() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |passed| passed.as_secs())
}

/// The time of now for the name of a file.
pub fn stamp_of_now() -> String {
    stamp(seconds_since_1970())
}

/// Such as `2026-12-23-141530Z`. The time is UTC, so it goes on evenly when clocks change.
pub fn stamp(seconds: u64) -> String {
    let (year, month, day) = date(seconds / 86_400);
    let of_day = seconds % 86_400;
    let (hour, minute, second) = (of_day / 3600, of_day / 60 % 60, of_day % 60);
    format!("{year:04}-{month:02}-{day:02}-{hour:02}{minute:02}{second:02}Z")
}

/// How long ago that was, for people. After a month it is the day.
pub fn ago(seconds: u64) -> String {
    let passed = seconds_since_1970().saturating_sub(seconds);
    match passed {
        0..60 => String::from("just now"),
        60..3600 => format!("{} min ago", passed / 60),
        3600..86_400 => format!("{} h ago", passed / 3600),
        86_400..172_800 => String::from("1 day ago"),
        172_800..2_592_000 => format!("{} days ago", passed / 86_400),
        _ => {
            let (year, month, day) = date(seconds / 86_400);
            format!("{year:04}-{month:02}-{day:02}")
        }
    }
}

/// Whether a file is called so: a stamp, a hyphen, and anything with this ending.
pub fn is_stamped(name: &str, ending: &str) -> bool {
    const PATTERN: &[u8] = b"0000-00-00-000000Z-";
    let bytes = name.as_bytes();
    if bytes.len() < PATTERN.len() || !name.ends_with(ending) {
        return false;
    }
    for i in 0..PATTERN.len() {
        let fits = if PATTERN[i] == b'0' { bytes[i].is_ascii_digit() } else { bytes[i] == PATTERN[i] };
        if !fits {
            return false;
        }
    }
    true
}

/// The year, month and day that begins so many days after 1 January 1970.
fn date(days: u64) -> (u64, u64, u64) {
    // From 1 March of the year 0, so that a leap day is the last of its year. 400 years have 146,097 days.
    let days = days + 719_468;
    let (era, of_era) = (days / 146_097, days % 146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    // From March on, five months have 153 days.
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let (month, is_next_year) = if month < 10 { (month + 3, 0) } else { (month - 9, 1) };
    (era * 400 + year + is_next_year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_is_the_time_in_utc() {
        assert!(stamp(0) == "1970-01-01-000000Z" && stamp(1_798_035_330) == "2026-12-23-141530Z");
        // The last day of a leap year's February, and the day after it.
        assert!(stamp(951_782_400) == "2000-02-29-000000Z" && stamp(951_868_800) == "2000-03-01-000000Z");
        let name = format!("{}-falkenbruch.replay", stamp_of_now());
        assert!(is_stamped(&name, ".replay") && !is_stamped(&name, ".race") && !is_stamped("mine.replay", ".replay"));
    }

    #[test]
    fn how_long_ago_is_in_words() {
        let now = seconds_since_1970();
        assert!(ago(now) == "just now" && ago(now - 7300) == "2 h ago" && ago(now - 90_000) == "1 day ago");
        assert!(ago(1_000_000_000) == "2001-09-09");
    }
}
