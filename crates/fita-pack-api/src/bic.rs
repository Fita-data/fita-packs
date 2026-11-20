//! BIC (SWIFT code) checks every country shares, from ISO 9362.

use crate::country::is_assigned;

/// Length of a BIC that names an institution but no branch.
pub const INSTITUTION_LENGTH: usize = 8;
/// Length of a BIC with a branch code. `XXX` is the primary office.
pub const FULL_LENGTH: usize = 11;

/// The country code of a value shaped like a BIC: 4 uppercase letters or
/// digits for the institution, an assigned country code (see
/// [`crate::country`]), 2 letters or digits for the location and optionally 3
/// more for the branch.
pub fn country(value: &str) -> Option<&str> {
    let bytes = value.as_bytes();
    let alphanumeric = |b: &u8| b.is_ascii_uppercase() || b.is_ascii_digit();
    let shaped = matches!(bytes.len(), INSTITUTION_LENGTH | FULL_LENGTH)
        && bytes.iter().all(alphanumeric)
        && bytes[4..6].iter().all(u8::is_ascii_uppercase);
    (shaped && is_assigned(&value[4..6])).then(|| &value[4..6])
}

/// The institution of a value shaped like a BIC: institution, country and
/// location, without the branch. Two BICs with the same institution name the
/// same bank.
pub fn institution(value: &str) -> Option<&str> {
    country(value)?;
    Some(&value[..INSTITUTION_LENGTH])
}
