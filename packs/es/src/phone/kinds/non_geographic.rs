use fita_pack_api::{KindStrategy, Warning};

use super::{check_length, recognises};

/// Numbers not tied to a place: free (`800`, `900`), premium (`803`, `806`,
/// `807`), shared cost (`901`, `902`), personal (`70`) and corporate (`51`).
pub(super) struct NonGeographic;

impl KindStrategy for NonGeographic {
    fn kind(&self) -> &'static str {
        "non_geographic"
    }

    fn recognises(&self, value: &str) -> bool {
        recognises(value, starts_non_geographic)
    }

    fn check(&self, value: &str) -> Option<Warning> {
        check_length(value)
    }
}

fn starts_non_geographic(digits: &[u8]) -> bool {
    matches!(
        digits,
        [b'8' | b'9', b'0', b'0', ..]
            | [b'8', b'0', b'3' | b'6' | b'7', ..]
            | [b'9', b'0', b'1' | b'2', ..]
            | [b'7', b'0', ..]
            | [b'5', b'1', ..]
    )
}
