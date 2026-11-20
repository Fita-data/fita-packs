//! Validators built from one strategy per kind of value, stacked.

use crate::codes::{UNEXPECTED_KIND, UNKNOWN_FORMAT};
use crate::{Validation, Warning};

/// One kind of value, such as a Spanish company id: how to recognise its
/// shape and how to check a value of that shape.
pub trait KindStrategy: Sync {
    /// The kind, such as `cif`. Lowercase and unique in its stack.
    fn kind(&self) -> &'static str;

    /// Whether `value` has the shape of this kind. Shapes of the strategies in
    /// a stack never overlap, so at most one recognises a value.
    fn recognises(&self, value: &str) -> bool;

    /// What is wrong with a value this strategy recognises, if anything.
    fn check(&self, value: &str) -> Option<Warning>;
}

/// Strategies stacked into one validator.
pub struct KindStack {
    /// What the values are called in messages, such as `tax id`.
    pub subject: &'static str,
    /// Message when no strategy recognises a value.
    pub unknown_format: &'static str,
    pub strategies: &'static [&'static dyn KindStrategy],
}

impl KindStack {
    /// Every kind of the stack, in order.
    pub fn kinds(&self) -> Vec<&'static str> {
        self.strategies
            .iter()
            .map(|strategy| strategy.kind())
            .collect()
    }

    /// Checks `value` with the strategy that recognises it.
    ///
    /// Without `kinds` every strategy may. With `kinds` only those may: a value
    /// another strategy recognises gets `unexpected_kind` and is not checked
    /// further, and a value none recognises gets `unknown_format`.
    pub fn validate(&self, value: &str, kinds: Option<&[&str]>) -> Validation {
        let Some(strategy) = self.strategies.iter().find(|s| s.recognises(value)) else {
            return Validation {
                kind: None,
                warnings: vec![Warning::new(UNKNOWN_FORMAT, self.unknown_format)],
            };
        };
        let kind = strategy.kind();
        let warnings = match kinds {
            Some(kinds) if !kinds.contains(&kind) => vec![self.unexpected(kind, kinds)],
            _ => strategy.check(value).into_iter().collect(),
        };
        Validation {
            kind: Some(kind),
            warnings,
        }
    }

    fn unexpected(&self, kind: &str, kinds: &[&str]) -> Warning {
        let expected = if kinds.is_empty() {
            "none".to_string()
        } else {
            kinds.join(" or ")
        };
        let message = format!("the {} is a {kind}, expected {expected}", self.subject);
        Warning::new(UNEXPECTED_KIND, &message)
    }
}
