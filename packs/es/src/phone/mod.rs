//! `es_phone`: Spanish phone numbers in E.164, `+34` and 9 digits.

mod kinds;
mod normalize;
mod validate;

pub use normalize::normalize;
pub use validate::{kinds, validate};

/// Whether a phone says it is Spanish: it starts with `+34`.
pub fn claims(value: &str) -> bool {
    value.starts_with(COUNTRY_CODE)
}

/// Country code of Spain, with the `+` that starts every E.164 number.
const COUNTRY_CODE: &str = "+34";
/// Digits of every Spanish number after the country code.
const NATIONAL_LENGTH: usize = 9;
