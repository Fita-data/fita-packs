//! `es_date`: dates as written in Spain, read with the date pattern every
//! pack shares (`fita_pack_api::date`) and written in ISO 8601.

use fita_pack_api::Validation;
use fita_pack_api::date::{Order, Reading};

/// How dates are read in Spain: day, month and year, as in `12/03/2024`, and
/// month names in Spanish, as in `12 de marzo de 2024` or `12-mar-24`.
pub const READING: Reading = Reading {
    order: Order::DayMonthYear,
    months: &[
        ("enero", 1),
        ("ene", 1),
        ("febrero", 2),
        ("feb", 2),
        ("marzo", 3),
        ("mar", 3),
        ("abril", 4),
        ("abr", 4),
        ("mayo", 5),
        ("may", 5),
        ("junio", 6),
        ("jun", 6),
        ("julio", 7),
        ("jul", 7),
        ("agosto", 8),
        ("ago", 8),
        ("septiembre", 9),
        ("setiembre", 9),
        ("sept", 9),
        ("sep", 9),
        ("set", 9),
        ("octubre", 10),
        ("oct", 10),
        ("noviembre", 11),
        ("nov", 11),
        ("diciembre", 12),
        ("dic", 12),
    ],
    skip: &[
        "de",
        "del",
        "lunes",
        "martes",
        "miercoles",
        "jueves",
        "viernes",
        "sabado",
        "domingo",
        "º",
    ],
};

/// Writes a date in ISO 8601: `12/03/2024` and `12 de marzo de 2024` are
/// `2024-03-12`. Values that are not dates are returned unchanged.
pub fn normalize(value: &str) -> String {
    READING.normalize(value)
}

/// `es_date` reports no kinds.
pub fn kinds() -> Vec<&'static str> {
    Vec::new()
}

/// `invalid_date` for a day that does not exist, `unknown_format` for a
/// value that is not a date. `kinds` is ignored.
pub fn validate(value: &str, _kinds: Option<&[&str]>) -> Validation {
    READING.validate(value)
}

/// Whether a date says it is written the Spanish way: a month in Spanish, or
/// numbers that only make a date as day, month and year, as in `25/03/2024`.
pub fn claims(value: &str) -> bool {
    READING.claims(value)
}
