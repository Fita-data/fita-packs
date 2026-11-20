use fita_pack_api::codes::FOREIGN_COUNTRY;
use fita_pack_api::{Validation, Warning};

use super::kinds::STACK;
use super::{COUNTRY_CODE, area};

/// Every kind [`validate`] reports: `geographic` (fixed or mobile, which the
/// United States does not tell apart), `personal`, `toll_free` and `premium`.
pub fn kinds() -> Vec<&'static str> {
    STACK.kinds()
}

/// Checks a phone number after [`normalize`](super::normalize). A number with
/// another country code, or with the area code of another country of `+1`,
/// gets `foreign_country`, with that country when the area code says it. A US
/// number is checked by the strategy of its kind. With `kinds`, only those
/// kinds are accepted.
pub fn validate(value: &str, kinds: Option<&[&str]>) -> Validation {
    let foreign = |country: Option<&str>| {
        let warning = Warning::new(FOREIGN_COUNTRY, "the phone is of another country");
        Validation {
            kind: None,
            warnings: vec![match country {
                Some(country) => warning.in_country(country),
                None => warning,
            }],
        }
    };
    let Some(national) = value.strip_prefix(COUNTRY_CODE) else {
        if value.starts_with('+') {
            return foreign(None);
        }
        return STACK.validate(value, kinds);
    };
    if let Some(country) = national.get(..3).and_then(area::other_country) {
        return foreign(Some(country));
    }
    STACK.validate(value, kinds)
}
