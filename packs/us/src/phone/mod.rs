//! `us_phone`: US phone numbers in E.164, `+1` and 10 digits: a 3 digit area
//! code, a 3 digit exchange and 4 digits. Area codes are those of
//! `data/area_codes.csv`, which also knows the other countries of `+1`.

mod area;
mod kinds;
mod normalize;
mod validate;

pub use normalize::normalize;
pub use validate::{kinds, validate};

/// Country code of the North American Numbering Plan, with the `+`.
const COUNTRY_CODE: &str = "+1";
/// Digits of every number after the country code.
const NATIONAL_LENGTH: usize = 10;

/// Whether a phone says it is from the United States: `+1` and a US area
/// code. Other countries share `+1`, so the area code decides.
pub fn claims(value: &str) -> bool {
    value
        .strip_prefix(COUNTRY_CODE)
        .and_then(|national| national.get(..3))
        .is_some_and(|code| area::us_kind(code).is_some())
}
