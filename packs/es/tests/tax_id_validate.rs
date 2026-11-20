//! The `es_tax_id` validator on values as the engine passes them: normalized,
//! without prefix.

use fita_pack_api::codes::{INVALID_CHECK_DIGIT, MISSING_CHECK_DIGIT, PLACEHOLDER, UNKNOWN_FORMAT};
use fita_pack_es::tax_id::validate;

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
fn people_use_mod_23() {
    check_all(
        &[
            "48213576X",
            "30917264C",
            "05930418Y",
            "X4821357M",
            "Y3091726B",
            "Z7164382W",
        ],
        &[],
    );
    check_all(&["48213576A", "X4821357X"], &[INVALID_CHECK_DIGIT]);
}

#[test]
fn an_eight_digit_id_needs_the_letter_of_its_number() {
    // 30917264 % 23 gives C. No other letter is valid, and no Spanish format
    // puts the digits first and a free letter last.
    check_all(&["30917264C"], &[]);
    check_all(&["30917264A", "30917264Z"], &[INVALID_CHECK_DIGIT]);
}

#[test]
fn entities_use_a_digit_or_a_letter_by_type() {
    check_all(
        &[
            "B82135765",
            "A58301946",
            "Q2817465D",
            "G64029184",
            "G6402918D",
        ],
        &[],
    );
    check_all(
        &["B8213576E", "Q28174654", "G6402918E"],
        &[INVALID_CHECK_DIGIT],
    );
}

#[test]
fn klm_take_the_dni_letter_or_the_old_company_letter() {
    // 4821357 % 23 gives M; the company control of 4821357 is 2, letter C.
    check_all(&["K4821357M", "L4821357M", "M4821357C"], &[]);
    check_all(&["K4821357A", "M48213579"], &[INVALID_CHECK_DIGIT]);
}

#[test]
fn digits_without_a_letter_miss_the_check_digit() {
    check_all(&["48213576", "4821357", "1"], &[MISSING_CHECK_DIGIT]);
}

#[test]
fn wrong_shapes_are_unknown_formats() {
    check_all(
        &[
            "",
            "ES",
            "HELLO123",
            "HELLO1234",
            "B8213576",
            "482135769Z",
            "X48213576M",
            "I4821357A",
        ],
        &[UNKNOWN_FORMAT],
    );
}

#[test]
fn filler_numbers_are_placeholders_even_when_valid() {
    check_all(
        &[
            "00000000T",
            "11111111H",
            "99999999R",
            "12345678Z",
            "23456789D",
            "87654321X",
            "01234567L",
            "X0000000T",
            "B00000000",
            "B12345674",
        ],
        &[PLACEHOLDER],
    );
}

#[test]
fn a_placeholder_can_also_have_a_wrong_check_digit() {
    check_all(
        &["11111111A", "12345678A", "B12345675"],
        &[INVALID_CHECK_DIGIT, PLACEHOLDER],
    );
    check_all(
        &["12345678", "00000000"],
        &[MISSING_CHECK_DIGIT, PLACEHOLDER],
    );
    check_all(&["123456789"], &[INVALID_CHECK_DIGIT, PLACEHOLDER]);
}

#[test]
fn numbers_that_only_look_regular_are_not_placeholders() {
    check_all(&["00000001R", "12345679S", "11111112L", "B00001008"], &[]);
}

#[test]
fn warnings_do_not_repeat_the_value() {
    for value in ["48213576A", "HELLO123", "00000000T"] {
        let warnings = validate(value, None).warnings;
        assert_eq!(warnings.len(), 1);
        assert!(!warnings[0].message.contains(value));
    }
}
