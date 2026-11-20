use fita_pack_api::bic::{country, institution};
use fita_pack_api::codes::{FOREIGN_COUNTRY, UNKNOWN_BANK, UNKNOWN_FORMAT};
use fita_pack_api::{Validation, Warning};

use crate::bank::{COUNTRY, register};

/// `es_bic` reports no kinds.
pub fn kinds() -> Vec<&'static str> {
    Vec::new()
}

/// Checks a BIC as the engine passes it, 8 or 11 uppercase letters and
/// digits. A BIC of another country gets `foreign_country` with that country.
/// A Spanish BIC whose institution, its first 8 characters, is not a bank the
/// pack knows gets `unknown_bank`; the branch is not checked. `kinds` is
/// ignored.
pub fn validate(value: &str, _kinds: Option<&[&str]>) -> Validation {
    let warning = match (country(value), institution(value)) {
        (Some(country), _) if country != COUNTRY => {
            let message = format!("the BIC is of a bank of another country, {country}");
            Some(Warning::new(FOREIGN_COUNTRY, &message).in_country(country))
        }
        (Some(_), Some(institution)) if !register::has_institution(institution) => {
            Some(Warning::new(
                UNKNOWN_BANK,
                "the BIC is not of a Spanish bank the pack knows",
            ))
        }
        (Some(_), _) => None,
        (None, _) => Some(Warning::new(UNKNOWN_FORMAT, "the value is not a BIC")),
    };
    Validation {
        kind: None,
        warnings: warning.into_iter().collect(),
    }
}
