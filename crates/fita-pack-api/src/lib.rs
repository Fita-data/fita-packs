//! Interface between Fita and pack functions.
//!
//! Functions receive a value after the engine has normalized it and removed
//! the prefixes listed in the manifest. For `tax_id` that means uppercase ASCII
//! letters and digits only. For `phone` it means ASCII digits, with a leading
//! `+` when the number was written with one. For `amount` it is the value
//! trimmed, with whitespace collapsed. A normalizer returns the canonical
//! form of the value; a validator then checks that form and never changes it.

pub mod bic;
mod bundle;
pub mod country;
pub mod currency;
pub mod date;
pub mod iban;
pub mod money;
mod stack;

pub use bundle::Bundle;
pub use stack::{KindStack, KindStrategy};

/// Warning codes shared by every pack, so reports group them across countries.
pub mod codes {
    /// The check digit does not match the rest of the value.
    pub const INVALID_CHECK_DIGIT: &str = "invalid_check_digit";
    /// The value does not have any format the pack knows.
    pub const UNKNOWN_FORMAT: &str = "unknown_format";
    /// The value looks right but has no check digit or letter at all.
    pub const MISSING_CHECK_DIGIT: &str = "missing_check_digit";
    /// The value is a filler such as all zeros or `12345678`, not a real id.
    /// It can still pass the check digit, so it must not be trusted to match.
    pub const PLACEHOLDER: &str = "placeholder";
    /// The value is of a kind the caller did not ask for, such as a
    /// person's id where only companies are accepted.
    pub const UNEXPECTED_KIND: &str = "unexpected_kind";
    /// The value belongs to another country than the pack's, such as a phone
    /// with a foreign country code.
    pub const FOREIGN_COUNTRY: &str = "foreign_country";
    /// The value has a known format but too many or too few digits.
    pub const INVALID_LENGTH: &str = "invalid_length";
    /// The value names a bank, by its code or its BIC, that the pack does not
    /// know in its country.
    pub const UNKNOWN_BANK: &str = "unknown_bank";
    /// The amount is in another currency than the pack's home currency.
    pub const FOREIGN_CURRENCY: &str = "foreign_currency";
    /// The value is written like a date, but that day does not exist, such
    /// as the 31st of February.
    pub const INVALID_DATE: &str = "invalid_date";
    /// The amount names a currency the pack does not know.
    pub const UNKNOWN_CURRENCY: &str = "unknown_currency";
    /// The amount has decimals its currency does not have, such as a
    /// fraction of a euro cent.
    pub const INVALID_DECIMALS: &str = "invalid_decimals";
}

/// A problem found in a value. The message never repeats the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub code: String,
    pub message: String,
    /// ISO 3166-1 code of the country the value belongs to, when it is not the
    /// pack's, such as `DE` for a German IBAN. Fita counts values per country
    /// so reports show which packs are missing. Set it with
    /// [`Warning::in_country`].
    pub country: Option<String>,
}

impl Warning {
    pub fn new(code: &str, message: &str) -> Self {
        Self {
            code: code.to_string(),
            message: message.to_string(),
            country: None,
        }
    }

    /// The same warning, about a value of `country`, an assigned ISO 3166-1
    /// code (see [`country::is_assigned`]).
    pub fn in_country(self, country: &str) -> Self {
        Self {
            country: Some(country.to_string()),
            ..self
        }
    }
}

/// Returns the canonical form of a value, such as restoring lost leading zeros.
pub type Normalizer = fn(&str) -> String;

/// What a validator found in one value.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Validation {
    /// The kind of value it recognised, one of the kinds the validator
    /// declares (for example `cif`), or `None` when the format is unknown.
    pub kind: Option<&'static str>,
    pub warnings: Vec<Warning>,
}

/// Checks one normalized value. With `kinds`, only those kinds are
/// accepted; without, any kind the validator knows.
pub type Validator = fn(value: &str, kinds: Option<&[&str]>) -> Validation;

/// A normalizer and the name manifests use for it.
#[derive(Clone, Copy)]
pub struct NormalizerFn {
    pub name: &'static str,
    pub normalize: Normalizer,
}

/// A validator, the name manifests use for it and every kind it can report.
/// Projects can require some of those kinds for an attribute.
#[derive(Clone, Copy)]
pub struct ValidatorFn {
    pub name: &'static str,
    pub kinds: fn() -> Vec<&'static str>,
    pub validate: Validator,
}

/// Tells whether a value says it belongs to the pack, such as a phone that
/// starts with `+34` for Spain. It gets the value after the generic
/// normalization and the home pack's normalizer, so phones are in E.164 and
/// amounts in the canonical money form. Only values that say so are claimed:
/// a value that says nothing, such as `600 000 001`, goes to the home pack.
pub type Claim = fn(&str) -> bool;

/// A claim and the name manifests use for it.
#[derive(Clone, Copy)]
pub struct ClaimFn {
    pub name: &'static str,
    pub claims: Claim,
}

/// Every function one pack provides. Names start with the pack name, such as
/// `es_tax_id`, so packs never clash.
#[derive(Clone, Copy)]
pub struct PackFunctions {
    /// The pack, which is also its folder under `packs/`.
    pub pack: &'static str,
    pub normalizers: &'static [NormalizerFn],
    pub validators: &'static [ValidatorFn],
    /// Claims that route values of other countries to this pack when a
    /// project lists several packs for one attribute type.
    pub claims: &'static [ClaimFn],
}
