use fita_pack_api::{KindStrategy, Warning};

use super::{Parts, invalid_check_digit};

/// A person without DNI or NIE: K, L or M. The control is the NIF letter of
/// the 7 digits, or the company letter for ids issued before 2008, when these
/// letters were company types.
pub(super) struct Klm;

impl KindStrategy for Klm {
    fn kind(&self) -> &'static str {
        "klm"
    }

    fn recognises(&self, value: &str) -> bool {
        Parts::of(value).is_some_and(|parts| matches!(parts.first, b'K' | b'L' | b'M'))
    }

    fn check(&self, value: &str) -> Option<Warning> {
        let parts = Parts::of(value)?;
        let (_, entity_letter) = parts.entity_controls();
        invalid_check_digit(parts.has_person_letter(0) || parts.control == entity_letter)
    }
}
