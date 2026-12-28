use super::*;
use chrono::{FixedOffset, NaiveDate};

const SECONDS_PER_HOUR: i32 = 3600;
const PST_OFFSET_HOURS: i32 = -8;
const JST_OFFSET_HOURS: i32 = 9;

fn at(offset_hours: i32, y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<FixedOffset> {
    FixedOffset::east_opt(offset_hours * SECONDS_PER_HOUR)
        .unwrap()
        .with_ymd_and_hms(y, m, d, h, min, 0)
        .unwrap()
}

fn date(y: i32, m: u32, d: u32) -> GameDate {
    GameDate::Date(NaiveDate::from_ymd_opt(y, m, d).unwrap())
}

#[test]
fn evening_west_of_utc_stays_on_local_day() {
    // 18:22 PST on Dec 27 is 02:22 UTC on Dec 28.
    let now = at(PST_OFFSET_HOURS, 2026, 12, 27, 18, 22);
    assert_eq!(game_date_at(now), date(2026, 12, 27));
}

#[test]
fn morning_east_of_utc_stays_on_local_day() {
    // 01:00 JST on Dec 28 is 16:00 UTC on Dec 27.
    let now = at(JST_OFFSET_HOURS, 2026, 12, 28, 1, 0);
    assert_eq!(game_date_at(now), date(2026, 12, 28));
}
