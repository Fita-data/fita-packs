use fita_pack_api::codes::{UNKNOWN_CURRENCY, UNKNOWN_FORMAT};
use fita_pack_api::money::Problem;
use fita_pack_api::{Validation, Warning};

use super::READING;

/// `es_amount` reports no kinds.
pub fn kinds() -> Vec<&'static str> {
    Vec::new()
}

/// Checks an amount after [`normalize`](super::normalize).
///
/// Any other currency than the euro gets `foreign_currency` with the country
/// that issues it, such as `US` for `USD`. Decimals the currency does not
/// have, such as a fraction of a cent, give `invalid_decimals`. A currency
/// the pack does not know, including symbols other than `€`, gives
/// `unknown_currency`, and a value that is not an amount `unknown_format`.
/// `kinds` is ignored.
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
