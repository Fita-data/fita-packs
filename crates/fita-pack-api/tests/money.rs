//! The money pattern shared by every pack, with a made up reading.

use fita_pack_api::codes::{FOREIGN_CURRENCY, INVALID_DECIMALS};
use fita_pack_api::currency::{Currency, find};
use fita_pack_api::money::{Problem, Reading};

const EUR: Currency = Currency::new("EUR", 2);
const USD: Currency = Currency::new("USD", 2);

const READING: Reading = Reading {
    home: EUR,
    markers: &[("€", EUR), ("$", USD), ("EUROS", EUR)],
};

fn canonical(value: &str) -> Result<String, Problem> {
    READING.read(value).map(|amount| amount.canonical())
}

fn ok(value: &str) -> String {
    canonical(value).unwrap_or_else(|problem| panic!("{value:?}: {problem:?}"))
}

#[test]
fn the_last_of_two_separators_is_the_decimal_one() {
    assert_eq!(ok("1.234.567,89 €"), "1234567.89 EUR");
    assert_eq!(ok("1,234,567.89 €"), "1234567.89 EUR");
    assert_eq!(ok("1 234 567,89"), "1234567.89 EUR");
    assert_eq!(ok("1'234.50"), "1234.50 EUR");
    assert_eq!(ok("1’234.50"), "1234.50 EUR");
}

#[test]
fn a_repeated_separator_groups_thousands() {
    assert_eq!(ok("1.234.567"), "1234567.00 EUR");
    assert_eq!(ok("1,234,567"), "1234567.00 EUR");
}

#[test]
fn three_digits_after_one_separator_depend_on_the_currency() {
    // The euro has 2 decimals, so these group thousands.
    assert_eq!(ok("1.234 €"), "1234.00 EUR");
    assert_eq!(ok("1,234 €"), "1234.00 EUR");
    // A dinar has 3, so these are decimals.
    assert_eq!(ok("1,234 KWD"), "1.234 KWD");
    assert_eq!(ok("1.234 KWD"), "1.234 KWD");
    // A leading zero cannot start a group, so this is a decimal.
    assert_eq!(ok("0,125 €"), "0.1250 EUR");
}

#[test]
fn other_digit_counts_after_one_separator_are_decimals() {
    assert_eq!(ok("1,5"), "1.50 EUR");
    assert_eq!(ok("1.5"), "1.50 EUR");
    assert_eq!(ok("12,3456 €"), "12.3456 EUR");
    assert_eq!(ok(",50 €"), "0.50 EUR");
}

#[test]
fn the_currency_can_be_before_or_after_with_any_sign() {
    for value in [
        "-1.234,56 €",
        "€-1.234,56",
        "-€1.234,56",
        "1.234,56- €",
        "1.234,56 €-",
        "(1.234,56 €)",
        "− 1.234,56 EUR",
        "EUR -1.234,56",
        "-1.234,56 euros",
    ] {
        assert_eq!(ok(value), "-1234.56 EUR", "{value}");
    }
    assert_eq!(ok("+5 €"), "5.00 EUR");
    assert_eq!(ok("-0,00 €"), "0.00 EUR");
}

#[test]
fn iso_codes_are_read_by_every_reading() {
    assert_eq!(ok("CHF 1'234.5"), "1234.50 CHF");
    assert_eq!(ok("1.000 jpy"), "1000 JPY");
    assert_eq!(ok("1.234,00 JPY"), "1234 JPY");
    assert_eq!(ok("$1,234.56"), "1234.56 USD");
}

#[test]
fn values_that_are_not_amounts() {
    for value in [
        "",
        "EUR",
        "--5",
        "(-5)",
        "1.23.4",
        "12 34",
        "1.234,",
        "€ 5 EUR",
        "5 € 5",
        "1.2,3.4",
    ] {
        assert_eq!(canonical(value), Err(Problem::UnknownFormat), "{value}");
    }
    // A word where a currency goes is read as a currency the pack does not know.
    for value in ["12 XYZ", "5 €/mes", "¥500", "aprox. 5", "12a"] {
        assert_eq!(canonical(value), Err(Problem::UnknownCurrency), "{value}");
    }
}

#[test]
fn the_common_checks() {
    let codes = |value: &str| -> Vec<(String, Option<String>)> {
        let amount = READING.read(value).unwrap();
        READING
            .check(&amount)
            .into_iter()
            .map(|w| (w.code, w.country))
            .collect()
    };
    assert!(codes("1.234,56 €").is_empty());
    assert!(codes("0,500 €").is_empty());
    assert_eq!(
        codes("$5"),
        [(FOREIGN_CURRENCY.to_string(), Some("US".to_string()))]
    );
    assert_eq!(codes("0,125 €"), [(INVALID_DECIMALS.to_string(), None)]);
    assert_eq!(
        codes("5,5 JPY"),
        [
            (FOREIGN_CURRENCY.to_string(), Some("JP".to_string())),
            (INVALID_DECIMALS.to_string(), None)
        ]
    );
}

/// Reading the canonical form gives the same amount, for any input: checked
/// on inputs built from pieces with a fixed pseudo random sequence.
#[test]
fn reading_the_canonical_form_changes_nothing() {
    let pieces = [
        "0", "1", "5", "12", "123", "1234", "000", ".", ",", " ", "'", "-", "+", "(", ")", "€",
        "$", "EUR", "KWD", "JPY", "x",
    ];
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut amounts = 0;
    for _ in 0..20_000 {
        let length = 1 + (next() % 6) as usize;
        let value: String = (0..length)
            .map(|_| pieces[(next() % pieces.len() as u64) as usize])
            .collect();
        if let Ok(once) = canonical(&value) {
            amounts += 1;
            assert_eq!(canonical(&once).as_ref(), Ok(&once), "{value:?}");
        }
    }
    assert!(amounts > 1_000, "only {amounts} amounts");
    assert!(find("KWD").is_some());
}

#[test]
fn only_amounts_that_name_the_home_currency_are_claimed() {
    for value in ["5 €", "€5", "5.00 EUR", "1.234,56 euros", "-5 EUR"] {
        assert!(READING.claims(value), "{value}");
    }
    // No currency says nothing; another currency or no amount is not ours.
    for value in ["5", "1.234,56", "$5", "5.00 USD", "EUR", "12 34 €", ""] {
        assert!(!READING.claims(value), "{value}");
    }
}
