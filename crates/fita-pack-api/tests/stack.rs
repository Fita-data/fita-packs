//! `KindStack` with made up strategies: what each kind parameter gives.

use fita_pack_api::codes::{UNEXPECTED_KIND, UNKNOWN_FORMAT};
use fita_pack_api::{KindStack, KindStrategy, Warning};

/// Values that start with `P` and must end in 0.
struct Person;
/// Values that start with `C` and must end in 0.
struct Company;

fn ends_in_zero(value: &str) -> Option<Warning> {
    (!value.ends_with('0')).then(|| Warning::new("invalid_check_digit", "does not end in 0"))
}

impl KindStrategy for Person {
    fn kind(&self) -> &'static str {
        "person"
    }
    fn recognises(&self, value: &str) -> bool {
        value.starts_with('P')
    }
    fn check(&self, value: &str) -> Option<Warning> {
        ends_in_zero(value)
    }
}

impl KindStrategy for Company {
    fn kind(&self) -> &'static str {
        "company"
    }
    fn recognises(&self, value: &str) -> bool {
        value.starts_with('C')
    }
    fn check(&self, value: &str) -> Option<Warning> {
        ends_in_zero(value)
    }
}

const STACK: KindStack = KindStack {
    subject: "id",
    unknown_format: "not a person or a company",
    strategies: &[&Person, &Company],
};

fn codes(value: &str, kinds: Option<&[&str]>) -> Vec<String> {
    let validation = STACK.validate(value, kinds);
    validation.warnings.into_iter().map(|w| w.code).collect()
}

#[test]
fn kinds_come_from_the_strategies_in_order() {
    assert_eq!(STACK.kinds(), ["person", "company"]);
}

#[test]
fn without_kinds_the_strategy_that_recognises_the_value_checks_it() {
    assert_eq!(STACK.validate("P10", None).kind, Some("person"));
    assert_eq!(STACK.validate("C10", None).kind, Some("company"));
    assert!(codes("C10", None).is_empty());
    assert_eq!(codes("C11", None), ["invalid_check_digit"]);
}

#[test]
fn with_kinds_other_kinds_are_unexpected_and_not_checked() {
    assert!(codes("C10", Some(&["company"])).is_empty());
    assert_eq!(codes("C11", Some(&["company"])), ["invalid_check_digit"]);
    assert_eq!(codes("P11", Some(&["company"])), [UNEXPECTED_KIND]);
    assert!(codes("P10", Some(&["person", "company"])).is_empty());
}

#[test]
fn values_no_strategy_recognises_are_unknown() {
    let validation = STACK.validate("Z10", Some(&["company"]));
    assert_eq!(validation.kind, None);
    assert_eq!(validation.warnings[0].code, UNKNOWN_FORMAT);
    assert_eq!(validation.warnings[0].message, "not a person or a company");
}
