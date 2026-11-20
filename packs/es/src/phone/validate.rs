use fita_pack_api::codes::FOREIGN_COUNTRY;
use fita_pack_api::{Validation, Warning};

use super::COUNTRY_CODE;
use super::kinds::STACK;

/// Every kind [`validate`] reports: `mobile`, `landline` and `non_geographic`.
pub fn kinds() -> Vec<&'static str> {
    STACK.kinds()
}

/// Checks a phone number after [`normalize`](super::normalize). A number with
/// another country code gets `foreign_country` and no kind. A Spanish number
/// is checked by the strategy of its kind. With `kinds`, only those kinds are
/// accepted.
pub fn validate(value: &str, kinds: Option<&[&str]>) -> Validation {
    if value.starts_with('+') && !value.starts_with(COUNTRY_CODE) {
        return Validation {
            kind: None,
            warnings: vec![Warning::new(
                FOREIGN_COUNTRY,
                "the phone has the country code of another country",
            )],
        };
    }
    STACK.validate(value, kinds)
}
