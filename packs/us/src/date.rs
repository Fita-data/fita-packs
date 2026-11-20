//! `us_date`: dates as written in the United States, read with the date
//! pattern every pack shares (`fita_pack_api::date`) and written in ISO 8601.

use fita_pack_api::Validation;
use fita_pack_api::date::{Order, Reading};

/// How dates are read in the United States: month, day and year, as in
/// `03/12/2024`, and month names in English, as in `March 12th, 2024`.
pub const READING: Reading = Reading {
    order: Order::MonthDayYear,
    months: &[
        ("january", 1),
        ("jan", 1),
        ("february", 2),
        ("feb", 2),
        ("march", 3),
        ("mar", 3),
        ("april", 4),
        ("apr", 4),
        ("may", 5),
        ("june", 6),
        ("jun", 6),
        ("july", 7),
        ("jul", 7),
        ("august", 8),
        ("aug", 8),
        ("september", 9),
        ("sept", 9),
        ("sep", 9),
        ("october", 10),
        ("oct", 10),
        ("november", 11),
        ("nov", 11),
        ("december", 12),
        ("dec", 12),
    ],
    skip: &[
        "monday",
        "mon",
        "tuesday",
        "tue",
        "tues",
        "wednesday",
        "wed",
        "thursday",
        "thu",
        "thur",
        "thurs",
        "friday",
        "fri",
        "saturday",
        "sat",
        "sunday",
        "sun",
        "st",
        "nd",
        "rd",
        "th",
        "of",
        "the",
    ],
};

/// Writes a date in ISO 8601: `03/12/2024` and `March 12, 2024` are
/// `2024-03-12`. Values that are not dates are returned unchanged.
pub fn normalize(value: &str) -> String {
    READING.normalize(value)
}

/// `us_date` reports no kinds.
pub fn kinds() -> Vec<&'static str> {
    Vec::new()
}

/// `invalid_date` for a day that does not exist, `unknown_format` for a
/// value that is not a date. `kinds` is ignored.
pub fn validate(value: &str, _kinds: Option<&[&str]>) -> Validation {
    READING.validate(value)
}

/// Whether a date says it is written the US way: a month in English, or
/// numbers that only make a date as month, day and year, as in `03/25/2024`.
pub fn claims(value: &str) -> bool {
    READING.claims(value)
}
