use fita_pack_api::codes::PLACEHOLDER;
use fita_pack_api::{Validation, Warning};

use super::kinds::STACK;
use super::placeholder::is_placeholder;

/// Every kind [`validate`] reports: `dni`, `nie`, `klm` and `cif`.
pub fn kinds() -> Vec<&'static str> {
    STACK.kinds()
}

/// Checks a tax id after [`normalize`](super::normalize), without the `ES`
/// prefix, with the strategy of its kind. With `kinds`, only those kinds are
/// accepted. Adds `placeholder` when the number is filler such as `00000000T`.
pub fn validate(value: &str, kinds: Option<&[&str]>) -> Validation {
    let mut validation = STACK.validate(value, kinds);
    if is_placeholder(value) {
        validation.warnings.push(Warning::new(
            PLACEHOLDER,
            "the tax id looks like a placeholder, not a real id",
        ));
    }
    validation
}
