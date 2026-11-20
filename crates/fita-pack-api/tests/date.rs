//! The date pattern shared by every pack, with made up readings.

use fita_pack_api::codes::{INVALID_DATE, UNKNOWN_FORMAT};
use fita_pack_api::date::{Date, Order, Problem, Reading};

const DAY_FIRST: Reading = Reading {
    order: Order::DayMonthYear,
    months: &[("marzo", 3), ("mar", 3)],
    skip: &["de"],
};
const MONTH_FIRST: Reading = Reading {
    order: Order::MonthDayYear,
    months: &[("march", 3), ("mar", 3)],
    skip: &["th", "tuesday"],
};
const YEAR_FIRST: Reading = Reading {
    order: Order::YearMonthDay,
    months: &[],
    skip: &["年", "月", "日"],
};

fn iso(reading: &Reading, value: &str) -> Result<String, Problem> {
    reading.read(value).map(|date| date.iso())
}

#[test]
fn every_reading_knows_iso_8601_and_year_first_dates() {
    for reading in [&DAY_FIRST, &MONTH_FIRST, &YEAR_FIRST] {
        for value in [
            "2024-03-12",
            "2024-03-12T10:30:00Z",
            "2024-03-12T10:30:00+01:00",
            "2024-03-12 10:30",
            "20240312",
            "2024/03/12",
            "2024.3.12",
        ] {
            assert_eq!(iso(reading, value).as_deref(), Ok("2024-03-12"), "{value}");
        }
    }
}

#[test]
fn the_order_reads_numeric_dates() {
    assert_eq!(iso(&DAY_FIRST, "12/03/2024").as_deref(), Ok("2024-03-12"));
    assert_eq!(iso(&MONTH_FIRST, "12/03/2024").as_deref(), Ok("2024-12-03"));
    assert_eq!(iso(&YEAR_FIRST, "24/03/12").as_deref(), Ok("2024-03-12"));
    assert_eq!(
        iso(&YEAR_FIRST, "2024年3月12日").as_deref(),
        Ok("2024-03-12")
    );
    // Any character that is not a letter or digit separates.
    for value in ["12-03-2024", "12.03.2024", "12 03 2024", "12/3/2024"] {
        assert_eq!(
            iso(&DAY_FIRST, value).as_deref(),
            Ok("2024-03-12"),
            "{value}"
        );
    }
}

#[test]
fn two_digit_years_turn_at_70() {
    assert_eq!(iso(&DAY_FIRST, "1/1/69").as_deref(), Ok("2069-01-01"));
    assert_eq!(iso(&DAY_FIRST, "1/1/70").as_deref(), Ok("1970-01-01"));
    assert_eq!(iso(&DAY_FIRST, "1/1/00").as_deref(), Ok("2000-01-01"));
}

#[test]
fn a_named_month_needs_no_order() {
    assert_eq!(
        iso(&DAY_FIRST, "12 de marzo de 2024").as_deref(),
        Ok("2024-03-12")
    );
    assert_eq!(
        iso(&MONTH_FIRST, "Tuesday, March 12th, 2024").as_deref(),
        Ok("2024-03-12")
    );
    assert_eq!(
        iso(&MONTH_FIRST, "2024 Mar 12").as_deref(),
        Ok("2024-03-12")
    );
    assert_eq!(iso(&DAY_FIRST, "12-MAR-24").as_deref(), Ok("2024-03-12"));
    assert_eq!(iso(&MONTH_FIRST, "Mar 12 24").as_deref(), Ok("2024-03-12"));
}

#[test]
fn a_time_after_the_date_is_left_out() {
    assert_eq!(
        iso(&DAY_FIRST, "12/03/2024 10:30:15").as_deref(),
        Ok("2024-03-12")
    );
    assert_eq!(
        iso(&MONTH_FIRST, "03/12/2024 3:45 PM").as_deref(),
        Ok("2024-03-12")
    );
}

#[test]
fn days_must_exist() {
    for value in [
        "31/02/2024",
        "29/02/2023",
        "2024-02-30",
        "0/1/2024",
        "13/13/2024",
        "20240230",
    ] {
        assert_eq!(iso(&DAY_FIRST, value), Err(Problem::InvalidDate), "{value}");
    }
    assert_eq!(iso(&DAY_FIRST, "29/02/2024").as_deref(), Ok("2024-02-29"));
    assert_eq!(iso(&DAY_FIRST, "29/02/2000").as_deref(), Ok("2000-02-29"));
    assert_eq!(iso(&DAY_FIRST, "29/02/1900"), Err(Problem::InvalidDate));
    assert_eq!(Date::new(0, 1, 1), None);
}

#[test]
fn values_that_are_not_dates() {
    for value in [
        "",
        "2024",
        "March 2024",
        "12/03",
        "12/03/2024/5",
        "aprox. 12/03/2024",
        "12 de abril de 2024",
        "123/03/2024",
        "12/03/12345",
        "2024-03-12x",
    ] {
        assert_eq!(
            iso(&DAY_FIRST, value),
            Err(Problem::UnknownFormat),
            "{value}"
        );
    }
}

#[test]
fn normalize_and_validate_for_packs() {
    assert_eq!(DAY_FIRST.normalize("12/03/2024"), "2024-03-12");
    assert_eq!(DAY_FIRST.normalize("31/02/2024"), "31/02/2024");
    assert!(DAY_FIRST.validate("2024-03-12").warnings.is_empty());
    assert_eq!(
        DAY_FIRST.validate("31/02/2024").warnings[0].code,
        INVALID_DATE
    );
    assert_eq!(DAY_FIRST.validate("soon").warnings[0].code, UNKNOWN_FORMAT);
}

#[test]
fn dates_are_claimed_only_when_they_say_how_they_are_written() {
    // Only one order makes these a date.
    assert!(DAY_FIRST.claims("25/03/2024"));
    assert!(!MONTH_FIRST.claims("25/03/2024"));
    assert!(MONTH_FIRST.claims("03/25/2024"));
    // A month in the reading's languages.
    assert!(DAY_FIRST.claims("12 de marzo de 2024"));
    assert!(!MONTH_FIRST.claims("12 de marzo de 2024"));
    // Both orders read it, or every reading does: it says nothing.
    for value in [
        "03/12/2024",
        "05/05/2024",
        "2024-03-12",
        "20240312",
        "2024/03/12",
        "31/02/2024",
    ] {
        assert!(!DAY_FIRST.claims(value), "{value}");
        assert!(!MONTH_FIRST.claims(value), "{value}");
    }
}

/// Reading the ISO 8601 form gives the same date, for any input: checked on
/// inputs built from pieces with a fixed pseudo random sequence.
#[test]
fn normalizing_twice_changes_nothing() {
    let pieces = [
        "1", "12", "03", "25", "2024", "24", "/", "-", ".", " ", ",", ":", "T", "de", "marzo",
        "mar", "x", "20240312",
    ];
    let mut seed: u64 = 0x1234_5678_9ABC_DEF1;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut dates = 0;
    for _ in 0..20_000 {
        let length = 1 + (next() % 7) as usize;
        let value: String = (0..length)
            .map(|_| pieces[(next() % pieces.len() as u64) as usize])
            .collect();
        for reading in [&DAY_FIRST, &MONTH_FIRST] {
            let once = reading.normalize(&value);
            if once != value {
                dates += 1;
            }
            assert_eq!(reading.normalize(&once), once, "{value:?}");
        }
    }
    assert!(dates > 500, "only {dates} dates");
}
