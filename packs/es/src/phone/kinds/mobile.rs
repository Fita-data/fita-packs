use fita_pack_api::{KindStrategy, Warning};

use super::{check_length, recognises};

/// Mobile numbers: `6`, `71` to `74` and `78`, plus two small blocks inside
/// landline ranges, `969 06 09`, `969 06 10` and `973 90`.
pub(super) struct Mobile;

impl KindStrategy for Mobile {
    fn kind(&self) -> &'static str {
        "mobile"
    }

    fn recognises(&self, value: &str) -> bool {
        recognises(value, starts_mobile)
    }

    fn check(&self, value: &str) -> Option<Warning> {
        check_length(value)
    }
}

fn starts_mobile(digits: &[u8]) -> bool {
    matches!(
        digits,
        [b'6', ..]
            | [b'7', b'1'..=b'4' | b'8', ..]
            | [b'9', b'6', b'9', b'0', b'6', b'0', b'9', ..]
            | [b'9', b'6', b'9', b'0', b'6', b'1', b'0', ..]
            | [b'9', b'7', b'3', b'9', b'0', ..]
    )
}
