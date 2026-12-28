//! "Today" in the user's local time zone.
//!
//! `nhl_api::GameDate::today()` uses the UTC date, which is already tomorrow
//! during the evening in the Americas: use [`today`] instead.

use chrono::{DateTime, Local, TimeZone};
use nhl_api::GameDate;

/// Today's date in the local time zone.
pub fn today() -> GameDate {
    game_date_at(Local::now())
}

/// The calendar date of `now` in its own time zone.
pub(crate) fn game_date_at<Tz: TimeZone>(now: DateTime<Tz>) -> GameDate {
    GameDate::Date(now.date_naive())
}

#[cfg(test)]
#[path = "local_date_tests.rs"]
mod tests;
