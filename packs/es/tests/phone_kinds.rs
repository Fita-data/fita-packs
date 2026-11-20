//! `es_phone` with and without a list of accepted kinds.

use fita_pack_api::codes::{FOREIGN_COUNTRY, INVALID_LENGTH, UNEXPECTED_KIND, UNKNOWN_FORMAT};
use fita_pack_es::phone::{kinds, validate};

fn check(value: &str, accepted: Option<&[&str]>) -> (Option<&'static str>, Vec<String>) {
    let validation = validate(value, accepted);
    let codes = validation.warnings.into_iter().map(|w| w.code).collect();
    (validation.kind, codes)
}

#[test]
fn the_kinds_are_the_strategies_of_the_stack() {
    assert_eq!(kinds(), ["mobile", "landline", "non_geographic"]);
}

#[test]
fn the_first_digits_decide_the_kind() {
    for value in ["+34600000001", "+34710000001", "+34780000001"] {
        assert_eq!(check(value, None), (Some("mobile"), vec![]), "{value}");
    }
    for value in ["+34910000001", "+34810000001", "+34400000001"] {
        assert_eq!(check(value, None), (Some("landline"), vec![]), "{value}");
    }
    for value in [
        "+34900000001",
        "+34807000001",
        "+34700000001",
        "+34510000001",
    ] {
        assert_eq!(
            check(value, None),
            (Some("non_geographic"), vec![]),
            "{value}"
        );
    }
}

#[test]
fn mobile_blocks_inside_landline_ranges_are_mobile() {
    assert_eq!(check("+34969060901", None).0, Some("mobile"));
    assert_eq!(check("+34969061001", None).0, Some("mobile"));
    assert_eq!(check("+34973900001", None).0, Some("mobile"));
    assert_eq!(check("+34969060801", None).0, Some("landline"));
    assert_eq!(check("+34969061101", None).0, Some("landline"));
    assert_eq!(check("+34969070001", None).0, Some("landline"));
    assert_eq!(check("+34973910001", None).0, Some("landline"));
    assert_eq!(check("+34973800001", None).0, Some("landline"));
}

#[test]
fn a_number_of_the_wrong_length_keeps_its_kind() {
    assert_eq!(
        check("+3460000001", None),
        (Some("mobile"), vec![INVALID_LENGTH.to_string()])
    );
}

#[test]
fn with_kinds_only_those_are_accepted() {
    let mobile: &[&str] = &["mobile"];
    assert_eq!(
        check("+34600000001", Some(mobile)),
        (Some("mobile"), vec![])
    );
    assert_eq!(
        check("+34910000001", Some(mobile)),
        (Some("landline"), vec![UNEXPECTED_KIND.to_string()])
    );
    assert_eq!(
        check("+34300000001", Some(mobile)),
        (None, vec![UNKNOWN_FORMAT.to_string()])
    );
    assert_eq!(
        check("+33100000001", Some(mobile)),
        (None, vec![FOREIGN_COUNTRY.to_string()])
    );
}
