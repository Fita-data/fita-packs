//! One strategy per kind of Spanish tax id, stacked into [`STACK`].

mod cif;
mod dni;
mod klm;
mod nie;

use fita_pack_api::codes::INVALID_CHECK_DIGIT;
use fita_pack_api::{KindStack, Warning};

/// Every kind, in the order they are tried. Their shapes never overlap.
pub(super) const STACK: KindStack = KindStack {
    subject: "tax id",
    unknown_format: "the tax id is not a Spanish NIF, NIE or CIF",
    strategies: &[&dni::Dni, &nie::Nie, &klm::Klm, &cif::Cif],
};

const PERSON_LETTERS: &[u8; 23] = b"TRWAGMYFPDXBNJZSQVHLCKE";
const ENTITY_LETTERS: &[u8; 10] = b"JABCDEFGHI";
const DOUBLED_DIGIT_SUM: [u32; 10] = [0, 2, 4, 6, 8, 1, 3, 5, 7, 9];

/// A 9 character id: a leading character, 7 digits and a control character.
struct Parts {
    first: u8,
    /// The 7 digits as a number.
    number: u32,
    /// The company sum of the 7 digits.
    entity_sum: u32,
    control: u8,
}

impl Parts {
    fn of(value: &str) -> Option<Self> {
        let [first, middle @ .., control] = <[u8; 9]>::try_from(value.as_bytes()).ok()?;
        let mut number = 0;
        let mut entity_sum = 0;
        for (position, byte) in middle.into_iter().enumerate() {
            let digit = char::from(byte).to_digit(10)?;
            number = number * 10 + digit;
            entity_sum += if position % 2 == 0 {
                DOUBLED_DIGIT_SUM[digit as usize]
            } else {
                digit
            };
        }
        Some(Self {
            first,
            number,
            entity_sum,
            control,
        })
    }

    /// Whether the control is the person letter of `lead` followed by the 7 digits.
    fn has_person_letter(&self, lead: u8) -> bool {
        let number = u32::from(lead) * 10_000_000 + self.number;
        self.control == PERSON_LETTERS[(number % 23) as usize]
    }

    /// The company control as a digit and as a letter.
    fn entity_controls(&self) -> (u8, u8) {
        let check = (10 - self.entity_sum % 10) % 10;
        (b'0' + check as u8, ENTITY_LETTERS[check as usize])
    }
}

fn invalid_check_digit(valid: bool) -> Option<Warning> {
    (!valid).then(|| {
        Warning::new(
            INVALID_CHECK_DIGIT,
            "the check digit of the tax id does not match",
        )
    })
}
