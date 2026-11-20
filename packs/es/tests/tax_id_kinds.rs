//! `es_tax_id` with and without a list of accepted kinds.

use fita_pack_api::codes::{INVALID_CHECK_DIGIT, PLACEHOLDER, UNEXPECTED_KIND, UNKNOWN_FORMAT};
use fita_pack_es::tax_id::{kinds, validate};

fn check(value: &str, accepted: Option<&[&str]>) -> (Option<&'static str>, Vec<String>) {
    let validation = validate(value, accepted);
    let codes = validation.warnings.into_iter().map(|w| w.code).collect();
    (validation.kind, codes)
}

#[test]
fn the_kinds_are_the_strategies_of_the_stack() {
    assert_eq!(kinds(), ["dni", "nie", "klm", "cif"]);
}

#[test]
fn without_kinds_every_strategy_is_tried() {
    assert_eq!(check("48213576X", None), (Some("dni"), vec![]));
    assert_eq!(check("X4821357M", None), (Some("nie"), vec![]));
    assert_eq!(check("K4821357M", None), (Some("klm"), vec![]));
    assert_eq!(check("B82135765", None), (Some("cif"), vec![]));
    assert_eq!(check("48213576A", None).1, [INVALID_CHECK_DIGIT]);
    assert_eq!(
        check("HELLO123", None),
        (None, vec![UNKNOWN_FORMAT.to_string()])
    );
}

#[test]
fn with_kinds_only_those_strategies_check() {
    let cif: &[&str] = &["cif"];
    assert_eq!(check("B82135765", Some(cif)), (Some("cif"), vec![]));
    assert_eq!(check("B82135766", Some(cif)).1, [INVALID_CHECK_DIGIT]);
    // A valid NIF is not a valid CIF.
    assert_eq!(
        check("48213576X", Some(cif)),
        (Some("dni"), vec![UNEXPECTED_KIND.to_string()])
    );
    // Its own check digit is not looked at: it is the wrong kind already.
    assert_eq!(check("48213576A", Some(cif)).1, [UNEXPECTED_KIND]);
    assert_eq!(check("HELLO123", Some(cif)).1, [UNKNOWN_FORMAT]);
}

#[test]
fn several_kinds_can_be_accepted() {
    let people: &[&str] = &["dni", "nie", "klm"];
    for person in ["48213576X", "X4821357M", "K4821357M"] {
        assert!(check(person, Some(people)).1.is_empty(), "{person}");
    }
    assert_eq!(check("B82135765", Some(people)).1, [UNEXPECTED_KIND]);
}

#[test]
fn the_message_says_what_it_is_and_what_was_expected() {
    let warnings = validate("48213576X", Some(&["nie", "cif"])).warnings;
    assert_eq!(
        warnings[0].message,
        "the tax id is a dni, expected nie or cif"
    );
}

#[test]
fn placeholders_are_reported_whatever_the_kinds() {
    assert_eq!(
        check("00000000T", Some(&["cif"])).1,
        [UNEXPECTED_KIND, PLACEHOLDER]
    );
    assert_eq!(check("B00000000", Some(&["cif"])).1, [PLACEHOLDER]);
}

#[test]
fn an_empty_list_accepts_nothing() {
    assert_eq!(check("B82135765", Some(&[])).1, [UNEXPECTED_KIND]);
    let warnings = validate("B82135765", Some(&[])).warnings;
    assert_eq!(warnings[0].message, "the tax id is a cif, expected none");
}
