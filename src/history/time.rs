//! The times of the change view: seconds since 1970 in UTC, written as
//! `YYYY-MM-DDTHH:MM:SSZ`, and the calendar date `YYYY-MM-DD` (13a, 13b,
//! D141). The days are those of the proleptic Gregorian calendar.

use std::time::{SystemTime, UNIX_EPOCH};

const DAY: i64 = 86_400;

/// The time now, in seconds since 1970.
#[must_use]
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| i64::try_from(time.as_secs()).unwrap_or(i64::MAX))
}

/// The year, the month and the day of a count of days since 1970.
fn civil(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// The count of days since 1970 of a date.
fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + of_year;
    era * 146_097 + of_era - 719_468
}

/// The date of a time: `YYYY-MM-DD`, in UTC.
#[must_use]
pub fn utc_date(time: i64) -> String {
    let (year, month, day) = civil(time.div_euclid(DAY));
    format!("{year:04}-{month:02}-{day:02}")
}

/// The time: `YYYY-MM-DDTHH:MM:SSZ`, in UTC.
#[must_use]
pub fn utc_time(time: i64) -> String {
    let seconds = time.rem_euclid(DAY);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        utc_date(time),
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// The time with an offset of git (`+0900`): `YYYY-MM-DDTHH:MM:SS+09:00`,
/// the time of the clock with that offset (29a, `at`). An offset of
/// another form counts as UTC.
#[must_use]
pub fn offset_time(time: i64, offset: &str) -> String {
    let bytes = offset.as_bytes();
    let form = bytes.len() == 5
        && matches!(bytes[0], b'+' | b'-')
        && bytes[1..].iter().all(u8::is_ascii_digit);
    if !form {
        return utc_time(time);
    }
    let number = |from: usize| offset[from..from + 2].parse::<i64>().unwrap_or(0);
    let seconds = (number(1) * 60 + number(3)) * 60;
    let shift = if bytes[0] == b'-' { -seconds } else { seconds };
    let local = utc_time(time + shift);
    format!(
        "{}{}:{}",
        local.trim_end_matches('Z'),
        &offset[..3],
        &offset[3..]
    )
}

/// The time of a text `YYYY-MM-DDTHH:MM:SSZ`, or `None` when the text has
/// not this form or names no real date and time.
#[must_use]
pub fn parse_utc_time(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    let form = bytes.len() == 20
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            10 => *byte == b'T',
            13 | 16 => *byte == b':',
            19 => *byte == b'Z',
            _ => byte.is_ascii_digit(),
        });
    if !form {
        return None;
    }
    let number = |from: usize, to: usize| text[from..to].parse::<i64>().ok();
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let count = days(year, month, day);
    let real = (1..=12).contains(&month)
        && day >= 1
        && civil(count) == (year, month, day)
        && hour < 24
        && minute < 60
        && second < 60;
    real.then_some(count * DAY + hour * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use super::{offset_time, parse_utc_time, utc_date, utc_time};

    #[test]
    fn a_time_with_the_offset_of_the_clock() {
        assert_eq!(offset_time(0, "+0900"), "1970-01-01T09:00:00+09:00");
        assert_eq!(offset_time(0, "-0330"), "1969-12-31T20:30:00-03:30");
        assert_eq!(offset_time(0, "x"), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn times_and_dates_in_utc() {
        assert_eq!(utc_time(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_time(1_796_889_600), "2026-12-10T08:00:00Z");
        assert_eq!(utc_date(951_782_400), "2000-02-29");
        assert_eq!(utc_time(-1), "1969-12-31T23:59:59Z");
        for time in [0, 951_782_400, 1_796_889_659, 4_102_444_800] {
            assert_eq!(parse_utc_time(&utc_time(time)), Some(time));
        }
        for bad in [
            "2026-13-01T00:00:00Z",
            "2026-02-29T00:00:00Z",
            "2026-12-01T24:00:00Z",
            "2026-12-01T00:00:00",
            "2026-12-01 00:00:00Z",
            "+026-12-01T00:00:00Z",
        ] {
            assert_eq!(parse_utc_time(bad), None, "{bad}");
        }
    }
}
