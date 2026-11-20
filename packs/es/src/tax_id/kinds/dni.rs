use fita_pack_api::codes::MISSING_CHECK_DIGIT;
use fita_pack_api::{KindStrategy, Warning};

use super::{Parts, invalid_check_digit};

/// A Spanish citizen's NIF: 8 digits and the letter of their number. Also up
/// to 8 digits with no letter, an old DNI stored without it.
pub(super) struct Dni;

impl KindStrategy for Dni {
    fn kind(&self) -> &'static str {
        "dni"
    }

    fn recognises(&self, value: &str) -> bool {
        is_bare_number(value) || Parts::of(value).is_some_and(|parts| parts.first.is_ascii_digit())
    }

    fn check(&self, value: &str) -> Option<Warning> {
        if is_bare_number(value) {
            return Some(Warning::new(
                MISSING_CHECK_DIGIT,
                "the tax id has no check letter",
            ));
        }
        let parts = Parts::of(value)?;
        invalid_check_digit(parts.has_person_letter(parts.first - b'0'))
    }
}

fn is_bare_number(value: &str) -> bool {
    (1..=8).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_digit())
}
