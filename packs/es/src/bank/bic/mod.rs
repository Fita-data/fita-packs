//! `es_bic`: BICs (SWIFT codes) of Spanish banks.

mod validate;

pub use validate::{kinds, validate};

use crate::bank::COUNTRY;

/// Whether a BIC says it is of a Spanish bank: its country is `ES`.
pub fn claims(value: &str) -> bool {
    fita_pack_api::bic::country(value) == Some(COUNTRY)
}
