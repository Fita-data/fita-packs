use fita_pack_api::iban::check_digits;

use super::ACCOUNT_LENGTH;
use crate::bank::COUNTRY;

/// Writes a Spanish account number of 20 digits, as old systems store it, as
/// an IBAN: `21000001050000000001` becomes `ES2121000001050000000001`. The
/// control digits inside the account are not checked here; the validator
/// reports them. Anything else is returned unchanged.
pub fn normalize(value: &str) -> String {
    let is_account = value.len() == ACCOUNT_LENGTH && value.bytes().all(|b| b.is_ascii_digit());
    match check_digits(COUNTRY, value) {
        Some(check) if is_account => format!("{COUNTRY}{check}{value}"),
        _ => value.to_string(),
    }
}
