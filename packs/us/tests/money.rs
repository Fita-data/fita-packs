//! `us_amount` with the money pattern every pack shares.

use fita_pack_api::codes::{FOREIGN_CURRENCY, INVALID_DECIMALS, UNKNOWN_CURRENCY};
use fita_pack_us::money::{claims, normalize, validate};

fn codes(value: &str) -> Vec<String> {
    validate(&normalize(value), None)
        .warnings
        .into_iter()
        .map(|w| w.code)
        .collect()
}

#[test]
fn dollars_in_any_us_form() {
    for (value, canonical) in [
        ("$1,234.56", "1234.56 USD"),
        ("1,234.56", "1234.56 USD"),
        ("($5)", "-5.00 USD"),
    ] {
        assert_eq!(normalize(value), canonical);
        assert!(codes(value).is_empty(), "{value}");
    }
}

#[test]
fn other_currencies_cents_and_unknown_symbols() {
    assert_eq!(codes("1.234,56 EUR"), [FOREIGN_CURRENCY]);
    assert_eq!(validate("5.00 EUR", None).warnings[0].country, None);
    assert_eq!(codes("$0.125"), [INVALID_DECIMALS]);
    assert_eq!(codes("€5"), [UNKNOWN_CURRENCY]);
}

#[test]
fn only_amounts_that_name_the_dollar_are_claimed() {
    assert!(claims("$5"));
    assert!(claims("5.00 USD"));
    assert!(!claims("5"));
    assert!(!claims("5.00 EUR"));
}
