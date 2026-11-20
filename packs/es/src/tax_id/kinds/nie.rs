use fita_pack_api::{KindStrategy, Warning};

use super::{Parts, invalid_check_digit};

/// A foreigner's NIF: X, Y or Z, read as 0, 1 or 2, then the NIF rule.
pub(super) struct Nie;

impl KindStrategy for Nie {
    fn kind(&self) -> &'static str {
        "nie"
    }

    fn recognises(&self, value: &str) -> bool {
        Parts::of(value).is_some_and(|parts| matches!(parts.first, b'X'..=b'Z'))
    }

    fn check(&self, value: &str) -> Option<Warning> {
        let parts = Parts::of(value)?;
        invalid_check_digit(parts.has_person_letter(parts.first - b'X'))
    }
}
