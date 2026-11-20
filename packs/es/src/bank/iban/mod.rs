//! `es_iban`: Spanish IBANs, `ES`, 2 check digits and a Spanish account
//! number (CCC) of 20 digits: bank, office, 2 control digits and number.

mod account;
mod normalize;
mod validate;

pub use normalize::normalize;
pub use validate::{kinds, validate};

use crate::bank::COUNTRY;

/// Whether an IBAN says it is Spanish: its country is `ES`.
pub fn claims(value: &str) -> bool {
    fita_pack_api::iban::country(value) == Some(COUNTRY)
}

/// Digits of a Spanish account number, the part of the IBAN after its check
/// digits.
const ACCOUNT_LENGTH: usize = 20;
