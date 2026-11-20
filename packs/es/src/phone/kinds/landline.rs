use fita_pack_api::{KindStrategy, Warning};

use super::{check_length, recognises};

/// Geographic numbers: `400` and most of the `8` and `9` ranges, except the
/// non geographic `80x` and `90x` and the mobile blocks inside `969` and `973`.
pub(super) struct Landline;

impl KindStrategy for Landline {
    fn kind(&self) -> &'static str {
        "landline"
    }

    fn recognises(&self, value: &str) -> bool {
        recognises(value, starts_landline)
    }

    fn check(&self, value: &str) -> Option<Warning> {
        check_length(value)
    }
}

fn starts_landline(digits: &[u8]) -> bool {
    match digits {
        // 969 and 973 hold mobile blocks, so they need more digits to decide.
        [b'9', b'6', b'9', b'0', b'6', rest @ ..] => matches!(
            rest,
            [b'0', b'0'..=b'8', ..] | [b'1', b'1'..=b'9', ..] | [b'2'..=b'9', ..]
        ),
        [b'9', b'6', b'9', b'0', b'0'..=b'5' | b'7'..=b'9', ..] => true,
        [b'9', b'6', b'9', b'1'..=b'9', ..] => true,
        [b'9', b'7', b'3', b'0'..=b'8', ..] => true,
        [b'9', b'7', b'3', b'9', b'1'..=b'9', ..] => true,
        [b'4', b'0', b'0', ..] => true,
        [b'8', b'1' | b'3' | b'5' | b'6', _, ..] => true,
        [b'8', b'2' | b'8', b'0'..=b'8', ..] => true,
        [b'8', b'4' | b'7', b'1'..=b'9', ..] => true,
        [b'9', b'1' | b'3' | b'5', _, ..] => true,
        [b'9', b'2' | b'6' | b'8', b'0'..=b'8', ..] => true,
        [b'9', b'4', b'1'..=b'9', ..] => true,
        [b'9', b'7', b'1' | b'2' | b'4'..=b'9', ..] => true,
        _ => false,
    }
}
