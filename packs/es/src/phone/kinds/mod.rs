//! One strategy per kind of Spanish phone number, stacked into [`STACK`].
//!
//! The ranges follow the Spanish numbering plan as published in Google's
//! libphonenumber metadata, version 9.0.43. Every Spanish number has 9 digits
//! after `+34`; its first digits decide the kind. Machine to machine ranges
//! (`590`) are not customer phones and are not recognised.

mod landline;
mod mobile;
mod non_geographic;

use fita_pack_api::codes::INVALID_LENGTH;
use fita_pack_api::{KindStack, Warning};

use super::{COUNTRY_CODE, NATIONAL_LENGTH};

/// Every kind, in the order they are tried. Their ranges never overlap.
pub(super) const STACK: KindStack = KindStack {
    subject: "phone",
    unknown_format: "the phone is not a Spanish number",
    strategies: &[
        &mobile::Mobile,
        &landline::Landline,
        &non_geographic::NonGeographic,
    ],
};

/// The digits after `+34`, if `value` is a Spanish number in E.164.
fn national(value: &str) -> Option<&[u8]> {
    let digits = value.strip_prefix(COUNTRY_CODE)?.as_bytes();
    digits.iter().all(u8::is_ascii_digit).then_some(digits)
}

/// Whether `value` is a Spanish number whose national digits `starts` accepts.
fn recognises(value: &str, starts: fn(&[u8]) -> bool) -> bool {
    national(value).is_some_and(starts)
}

/// The warning for a number in a known range with the wrong number of digits.
fn check_length(value: &str) -> Option<Warning> {
    let length = national(value)?.len();
    (length != NATIONAL_LENGTH).then(|| {
        Warning::new(
            INVALID_LENGTH,
            "a Spanish phone has 9 digits after the country code",
        )
    })
}
