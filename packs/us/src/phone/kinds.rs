//! One strategy per kind of US number, stacked into [`STACK`]. The area code
//! decides the kind, and area codes never have two.

use fita_pack_api::codes::{INVALID_LENGTH, UNKNOWN_FORMAT};
use fita_pack_api::{KindStack, KindStrategy, Warning};

use super::{COUNTRY_CODE, NATIONAL_LENGTH, area};

pub(super) const STACK: KindStack = KindStack {
    subject: "phone",
    unknown_format: "the phone is not a US number",
    strategies: &[
        &ByArea("geographic"),
        &ByArea("personal"),
        &ByArea("toll_free"),
        &ByArea("premium"),
    ],
};

/// The numbers of the US area codes of one kind.
struct ByArea(&'static str);

impl KindStrategy for ByArea {
    fn kind(&self) -> &'static str {
        self.0
    }

    fn recognises(&self, value: &str) -> bool {
        national(value)
            .and_then(|digits| digits.get(..3))
            .is_some_and(|code| area::us_kind(code) == Some(self.0))
    }

    fn check(&self, value: &str) -> Option<Warning> {
        let digits = national(value)?;
        if digits.len() != NATIONAL_LENGTH {
            return Some(Warning::new(
                INVALID_LENGTH,
                "a US phone has 10 digits after the country code",
            ));
        }
        (!exchange_in_use(digits))
            .then(|| Warning::new(UNKNOWN_FORMAT, "the exchange of the phone is not in use"))
    }
}

/// The digits after `+1`, if `value` is a number of the plan in E.164.
fn national(value: &str) -> Option<&str> {
    let digits = value.strip_prefix(COUNTRY_CODE)?;
    digits.bytes().all(|b| b.is_ascii_digit()).then_some(digits)
}

/// Whether the exchange, the 3 digits after the area code, can be in use: it
/// does not start with 0 or 1, and area code 983 only uses exchanges that do
/// not start with 6.
fn exchange_in_use(digits: &str) -> bool {
    let exchange = digits.as_bytes()[3];
    let in_plan = (b'2'..=b'9').contains(&exchange);
    in_plan && !(digits.starts_with("983") && exchange == b'6')
}
