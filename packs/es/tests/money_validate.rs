//! `es_amount` on values as the engine passes them, after
//! `es_amount::normalize`.

use fita_pack_api::codes::{FOREIGN_CURRENCY, INVALID_DECIMALS, UNKNOWN_CURRENCY, UNKNOWN_FORMAT};
use fita_pack_es::money::{kinds, normalize, validate};

fn codes(value: &str) -> Vec<String> {
    validate(&normalize(value), None)
        .warnings
        .into_iter()
        .map(|w| w.code)
        .collect()
}

#[test]
fn euros_in_any_spanish_form_are_valid() {
    for value in [
        "1.234,56 €",
        "1234,56",
        "1.234 euros",
        "EUR 5",
        "€5",
        "0,50 €",
    ] {
        assert!(codes(value).is_empty(), "{value}");
        assert_eq!(validate(&normalize(value), None).kind, None);
    }
}

#[test]
fn a_euro_has_100_cents() {
    assert_eq!(codes("0,125 €"), [INVALID_DECIMALS]);
    assert_eq!(codes("1,2345"), [INVALID_DECIMALS]);
    // Zeros past the cents are no decimals.
    assert!(codes("0,500 €").is_empty());
}

#[test]
fn only_the_euro_has_a_symbol_or_a_word() {
    // Symbols of other currencies and the peseta are not used in Spain.
    for value in [
        "$1,234.56",
        "1.234,56 US$",
        "£5",
        "1.000 ptas",
        "10.000 pesetas",
        "1000 ESP",
    ] {
        assert_eq!(codes(value), [UNKNOWN_CURRENCY], "{value}");
    }
}

#[test]
fn other_currencies_only_warn_and_name_their_country() {
    for (value, country) in [
        ("USD 1,234.56", Some("US")),
        ("1.234,56 USD", Some("US")),
        ("GBP 5", Some("GB")),
        ("CHF 5", Some("CH")),
        ("5 XOF", None),
    ] {
        let warnings = validate(&normalize(value), None).warnings;
        assert_eq!(warnings[0].code, FOREIGN_CURRENCY, "{value}");
        assert_eq!(warnings[0].country.as_deref(), country, "{value}");
    }
}

#[test]
fn values_that_are_not_amounts_of_a_known_currency() {
    assert_eq!(codes("12 XYZ"), [UNKNOWN_CURRENCY]);
    assert_eq!(codes("¥500"), [UNKNOWN_CURRENCY]);
    assert_eq!(codes("aprox. 1.000 €"), [UNKNOWN_FORMAT]);
    assert_eq!(codes("EUR"), [UNKNOWN_FORMAT]);
}

#[test]
fn normalizing_gives_the_canonical_form_once() {
    for (value, canonical) in [
        ("1.234,5 €", "1234.50 EUR"),
        ("USD 1,234.56", "1234.56 USD"),
        ("0,125 €", "0.1250 EUR"),
    ] {
        assert_eq!(normalize(value), canonical);
        assert_eq!(normalize(canonical), canonical);
    }
    assert_eq!(normalize("aprox. 5 €"), "aprox. 5 €");
}

#[test]
fn no_kinds() {
    assert!(kinds().is_empty());
}
