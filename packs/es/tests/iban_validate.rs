//! The `es_iban` validator on values as the engine passes them, after
//! `es_iban::normalize`. Account numbers are made up; bank codes are real.

use fita_pack_api::codes::{
    FOREIGN_COUNTRY, INVALID_CHECK_DIGIT, INVALID_LENGTH, UNKNOWN_BANK, UNKNOWN_FORMAT,
};
use fita_pack_es::bank::iban::{kinds, validate};

fn codes(value: &str) -> Vec<String> {
    validate(value, None)
        .warnings
        .into_iter()
        .map(|w| w.code)
        .collect()
}

#[test]
fn spanish_ibans_of_known_banks_are_valid() {
    for value in [
        "ES2121000001050000000001",
        "ES1400490001510000000002",
        "ES4401820001340000000003",
        // A bank that merged away: its IBANs are still in old records.
        "ES4020380001190000000004",
    ] {
        assert!(codes(value).is_empty(), "{value}");
        assert_eq!(validate(value, None).kind, None);
    }
}

#[test]
fn both_check_digits_must_match() {
    // The IBAN check digits.
    assert_eq!(codes("ES2021000001050000000001"), [INVALID_CHECK_DIGIT]);
    // The control digits of the account, with right IBAN check digits.
    assert_eq!(codes("ES5621000001060000000001"), [INVALID_CHECK_DIGIT]);
}

#[test]
fn the_bank_must_be_one_the_pack_knows() {
    assert_eq!(codes("ES5099990001480000000006"), [UNKNOWN_BANK]);
}

#[test]
fn a_spanish_iban_has_24_characters_and_digits_only() {
    assert_eq!(codes("ES212100000105000000001"), [INVALID_LENGTH]);
    assert_eq!(codes("ES21210000010500000000012"), [INVALID_LENGTH]);
    assert_eq!(codes("ES21ABCD0001050000000001"), [UNKNOWN_FORMAT]);
}

#[test]
fn ibans_of_other_countries_get_a_warning_and_their_shared_check() {
    assert_eq!(codes("DE36100100100000000001"), [FOREIGN_COUNTRY]);
    assert_eq!(codes("FR1930001000010000000001X01"), [FOREIGN_COUNTRY]);
    assert_eq!(
        codes("DE37100100100000000001"),
        [FOREIGN_COUNTRY, INVALID_CHECK_DIGIT]
    );
}

#[test]
fn a_foreign_iban_names_its_country() {
    let warnings = validate("DE36100100100000000001", None).warnings;
    assert_eq!(warnings[0].country.as_deref(), Some("DE"));
    assert!(
        warnings[0].message.ends_with("DE"),
        "{}",
        warnings[0].message
    );
    let warnings = validate("DE37100100100000000001", None).warnings;
    // Only the foreign country warning is about the country.
    assert_eq!(warnings[1].country, None);
    for value in [
        "ES5099990001480000000006",
        "ES2021000001050000000001",
        "12345",
    ] {
        for warning in validate(value, None).warnings {
            assert_eq!(warning.country, None, "{value}");
        }
    }
}

#[test]
fn values_that_are_not_ibans() {
    for value in ["NOTANIBAN", "12345", "21000001050000000001", ""] {
        assert_eq!(codes(value), [UNKNOWN_FORMAT], "{value}");
    }
}

#[test]
fn no_kinds_and_messages_never_repeat_the_value() {
    assert!(kinds().is_empty());
    for value in ["ES5099990001480000000006", "DE37100100100000000001"] {
        for warning in validate(value, None).warnings {
            assert!(!warning.message.contains(&value[4..]), "{value}");
        }
    }
}
