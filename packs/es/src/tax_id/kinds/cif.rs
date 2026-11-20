use fita_pack_api::{KindStrategy, Warning};

use super::{Parts, invalid_check_digit};

/// A legal entity: the entity type letter, 7 digits and a control that is a
/// digit, a letter or either, depending on the type.
pub(super) struct Cif;

impl KindStrategy for Cif {
    fn kind(&self) -> &'static str {
        "cif"
    }

    fn recognises(&self, value: &str) -> bool {
        Parts::of(value).is_some_and(|parts| {
            matches!(
                parts.first,
                b'A'..=b'H' | b'J' | b'N' | b'P'..=b'S' | b'U'..=b'W'
            )
        })
    }

    fn check(&self, value: &str) -> Option<Warning> {
        let parts = Parts::of(value)?;
        let (digit, letter) = parts.entity_controls();
        let control = parts.control;
        let valid = match parts.first {
            // Public bodies, religious, non resident and foreign entities.
            b'N' | b'P' | b'Q' | b'R' | b'S' | b'W' => control == letter,
            // Public and limited companies, joint ownerships and groups of
            // economic interest.
            b'A' | b'B' | b'E' | b'H' => control == digit,
            _ => control == digit || control == letter,
        };
        invalid_check_digit(valid)
    }
}
