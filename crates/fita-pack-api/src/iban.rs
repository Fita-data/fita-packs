//! IBAN checks every country shares, from ISO 13616. What a country adds, such
//! as its length or the check digits inside its account numbers, belongs to
//! its pack.

use crate::country::is_assigned;

/// Length of the shortest IBAN of any country.
pub const MIN_LENGTH: usize = 15;
/// Length of the longest IBAN ISO 13616 allows.
pub const MAX_LENGTH: usize = 34;

/// The country code of a value shaped like an IBAN in electronic format: an
/// assigned country code (see [`crate::country`]), two digits, then uppercase
/// letters and digits, between [`MIN_LENGTH`] and [`MAX_LENGTH`] characters in
/// all.
pub fn country(value: &str) -> Option<&str> {
    let bytes = value.as_bytes();
    let shaped = (MIN_LENGTH..=MAX_LENGTH).contains(&bytes.len())
        && bytes[..2].iter().all(u8::is_ascii_uppercase)
        && bytes[2..4].iter().all(u8::is_ascii_digit)
        && bytes[4..]
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    (shaped && is_assigned(&value[..2])).then(|| &value[..2])
}

/// Whether the check digits of a value shaped like an IBAN (see [`country`])
/// match the rest of it, with ISO 7064 MOD 97-10.
pub fn has_valid_check_digits(value: &str) -> bool {
    if country(value).is_none() {
        return false;
    }
    let (head, bban) = value.split_at(4);
    remainder(bban.bytes().chain(head.bytes())) == 1
}

/// The two check digits of the IBAN of `country`, two uppercase letters, and
/// `bban`, the account number in the country's own format. `None` when either
/// has anything but uppercase letters and digits.
pub fn check_digits(country: &str, bban: &str) -> Option<String> {
    let is_country = country.len() == 2 && country.bytes().all(|b| b.is_ascii_uppercase());
    let is_bban = bban
        .bytes()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    if !is_country || !is_bban {
        return None;
    }
    let rest = bban.bytes().chain(country.bytes()).chain(*b"00");
    Some(format!("{:02}", 98 - remainder(rest)))
}

/// Remainder modulo 97 of the number written by `chars`, uppercase letters and
/// digits only, with letters read as 10 to 35.
fn remainder(chars: impl Iterator<Item = u8>) -> u32 {
    chars.fold(0, |total, c| {
        if c.is_ascii_digit() {
            (total * 10 + u32::from(c - b'0')) % 97
        } else {
            (total * 100 + u32::from(c - b'A') + 10) % 97
        }
    })
}
