use fita_pack_api::codes::{
    FOREIGN_COUNTRY, INVALID_CHECK_DIGIT, INVALID_LENGTH, UNKNOWN_BANK, UNKNOWN_FORMAT,
};
use fita_pack_api::iban::{country, has_valid_check_digits};
use fita_pack_api::{Validation, Warning};

use super::ACCOUNT_LENGTH;
use super::account::has_valid_control_digits;
use crate::bank::{COUNTRY, register};

/// `es_iban` reports no kinds.
pub fn kinds() -> Vec<&'static str> {
    Vec::new()
}

/// Checks an IBAN after [`normalize`](super::normalize).
///
/// An IBAN of another country gets `foreign_country` with that country, plus
/// `invalid_check_digit` if its check digits, which every country shares, do
/// not match. A Spanish IBAN needs 24 characters, digits after `ES`, the right
/// IBAN check digits and account control digits, and the code of a bank the
/// pack knows, or it gets `unknown_bank`. `kinds` is ignored.
pub fn validate(value: &str, _kinds: Option<&[&str]>) -> Validation {
    Validation {
        kind: None,
        warnings: warnings(value),
    }
}

fn warnings(value: &str) -> Vec<Warning> {
    let Some(country) = country(value) else {
        return vec![Warning::new(UNKNOWN_FORMAT, "the value is not an IBAN")];
    };
    let check_digits = || {
        Warning::new(
            INVALID_CHECK_DIGIT,
            "the check digits of the IBAN do not match",
        )
    };
    if country != COUNTRY {
        let message = format!("the IBAN is of another country, {country}");
        let mut warnings = vec![Warning::new(FOREIGN_COUNTRY, &message).in_country(country)];
        if !has_valid_check_digits(value) {
            warnings.push(check_digits());
        }
        return warnings;
    }

    let account = &value.as_bytes()[4..];
    if account.len() != ACCOUNT_LENGTH {
        return vec![Warning::new(
            INVALID_LENGTH,
            "a Spanish IBAN has 24 characters",
        )];
    }
    if !account.iter().all(u8::is_ascii_digit) {
        return vec![Warning::new(
            UNKNOWN_FORMAT,
            "a Spanish account number has only digits",
        )];
    }
    let mut warnings = Vec::new();
    if !has_valid_check_digits(value) || !has_valid_control_digits(account) {
        warnings.push(check_digits());
    }
    if !register::has_code(&value[4..8]) {
        warnings.push(Warning::new(
            UNKNOWN_BANK,
            "the bank code of the IBAN is not a Spanish bank the pack knows",
        ));
    }
    warnings
}
