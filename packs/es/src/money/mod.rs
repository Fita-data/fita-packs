//! `es_amount`: amounts of money as written in Spain, read with the money
//! pattern every pack shares (`fita_pack_api::money`) and checked for the
//! euro.

mod normalize;
mod validate;

use fita_pack_api::currency::Currency;
use fita_pack_api::money::Reading;

pub use normalize::normalize;
pub use validate::{kinds, validate};

/// Whether an amount says it is in euros, with `€`, a word or `EUR`.
pub fn claims(value: &str) -> bool {
    READING.claims(value)
}

const EURO: Currency = Currency::new("EUR", 2);

/// How amounts are read in Spain: in euros unless they say otherwise. The
/// only symbol and words are the euro's; other currencies are read by their
/// ISO 4217 code, such as `USD`, which needs no entry.
pub const READING: Reading = Reading {
    home: EURO,
    markers: &[("€", EURO), ("EURO", EURO), ("EUROS", EURO)],
};
