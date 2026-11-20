//! `es_tax_id`: Spanish tax ids (NIF, NIE and company NIF).

mod kinds;
mod normalize;
mod placeholder;
mod validate;

pub use normalize::normalize;
pub use validate::{kinds, validate};
