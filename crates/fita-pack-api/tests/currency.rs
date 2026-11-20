//! ISO 4217 currencies shared by every pack.

use fita_pack_api::currency::{ISO_4217, find};

#[test]
fn the_table_is_sorted_unique_and_iso_shaped() {
    assert!(ISO_4217.windows(2).all(|pair| pair[0].code < pair[1].code));
    for currency in ISO_4217 {
        assert!(
            currency.code.len() == 3 && currency.code.bytes().all(|b| b.is_ascii_uppercase()),
            "{currency:?}"
        );
        assert!(currency.minor_units <= 4, "{currency:?}");
    }
}

#[test]
fn minor_units_follow_iso_4217() {
    for (code, minor_units) in [("EUR", 2), ("USD", 2), ("JPY", 0), ("KWD", 3), ("CLF", 4)] {
        assert_eq!(
            find(code).map(|c| c.minor_units),
            Some(minor_units),
            "{code}"
        );
    }
    // Not money amounts, or not a currency, or not uppercase.
    for code in ["XAU", "XDR", "ESP", "ABC", "eur", ""] {
        assert_eq!(find(code), None, "{code}");
    }
}

#[test]
fn the_country_of_a_currency_comes_from_its_code() {
    let country = |code| find(code).unwrap().country();
    assert_eq!(country("USD"), Some("US"));
    assert_eq!(country("GBP"), Some("GB"));
    assert_eq!(country("JPY"), Some("JP"));
    // Shared by several countries.
    assert_eq!(country("EUR"), None);
    assert_eq!(country("XOF"), None);
}
