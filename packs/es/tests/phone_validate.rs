//! The `es_phone` validator on values as the engine passes them, after
//! `es_phone::normalize`.

use fita_pack_api::codes::{FOREIGN_COUNTRY, INVALID_LENGTH, UNKNOWN_FORMAT};
use fita_pack_es::phone::validate;

fn check_all(values: &[&str], expected: &[&str]) {
    for value in values {
        let codes: Vec<String> = validate(value, None)
            .warnings
            .into_iter()
            .map(|w| w.code)
            .collect();
        assert_eq!(codes, expected, "{value}");
    }
}

#[test]
fn every_spanish_range_is_valid() {
    check_all(
        &[
            "+34600000001",
            "+34690000001",
            "+34710000001",
            "+34780000001",
            "+34910000001",
            "+34810000001",
            "+34400000001",
            "+34800000001",
            "+34900000001",
            "+34803000001",
            "+34902000001",
            "+34700000001",
            "+34510000001",
        ],
        &[],
    );
}

#[test]
fn any_other_country_code_is_foreign() {
    check_all(
        &["+33100000001", "+15550000001", "+351210000001"],
        &[FOREIGN_COUNTRY],
    );
}

#[test]
fn a_spanish_number_has_nine_digits() {
    check_all(
        &["+3460000001", "+346000000012", "+349100001", "+346"],
        &[INVALID_LENGTH],
    );
}

#[test]
fn unassigned_ranges_are_not_spanish_numbers() {
    check_all(
        &[
            "+34300000001",
            "+34100000001",
            "+34200000001",
            "+34750000001",
            "+34770000001",
            "+34790000001",
            "+34805000001",
            "+34890000001",
            "+34905000001",
            "+34990000001",
            "+34590000001",
            "+34",
        ],
        &[UNKNOWN_FORMAT],
    );
}

#[test]
fn values_without_a_country_code_are_not_checked_as_spanish() {
    // The normalizer always adds one, so this only happens without it.
    check_all(&["600000001", ""], &[UNKNOWN_FORMAT]);
}

#[test]
fn messages_never_repeat_the_value() {
    for value in ["+33100000001", "+3460000001", "+34300000001"] {
        for warning in validate(value, None).warnings {
            assert!(!warning.message.contains(&value[1..]), "{value}");
        }
    }
}
