//! `us_amount`: amounts of money as written in the United States, read with
//! the money pattern every pack shares (`fita_pack_api::money`).

use fita_pack_api::codes::{UNKNOWN_CURRENCY, UNKNOWN_FORMAT};
use fita_pack_api::currency::Currency;
use fita_pack_api::money::{Problem, Reading};
use fita_pack_api::{Validation, Warning};

const US_DOLLAR: Currency = Currency::new("USD", 2);

/// How amounts are read in the United States: in dollars unless they say
/// otherwise. Other currencies are read by their ISO 4217 code, such as `EUR`.
pub const READING: Reading = Reading {
    home: US_DOLLAR,
    markers: &[("$", US_DOLLAR), ("US$", US_DOLLAR)],
};

/// Writes an amount in the canonical form, such as `$1,234.5` as
/// `1234.50 USD`. Values that are not amounts are returned unchanged.
pub fn normalize(value: &str) -> String {
    READING
        .read(value)
        .map_or_else(|_| value.to_string(), |amount| amount.canonical())
}

/// `us_amount` reports no kinds.
pub fn kinds() -> Vec<&'static str> {
    Vec::new()
}

/// Checks an amount after [`normalize`]: `foreign_currency` with the issuing
/// country for other currencies, `invalid_decimals` for fractions of a cent,
/// `unknown_currency` and `unknown_format` for the rest. `kinds` is ignored.
pub fn validate(value: &str, _kinds: Option<&[&str]>) -> Validation {
    let warnings = match READING.read(value) {
        Ok(amount) => READING.check(&amount),
        Err(Problem::UnknownCurrency) => vec![Warning::new(
            UNKNOWN_CURRENCY,
            "the currency of the amount is not one the pack knows",
        )],
        Err(Problem::UnknownFormat) => vec![Warning::new(
            UNKNOWN_FORMAT,
            "the value is not an amount of money",
        )],
    };
    Validation {
        kind: None,
        warnings,
    }
}

/// Whether an amount says it is in dollars, with `$`, `US$` or `USD`.
pub fn claims(value: &str) -> bool {
    READING.claims(value)
}
