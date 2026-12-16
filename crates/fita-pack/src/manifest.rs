//! Typed view of `pack.yaml`.
//!
//! Unknown keys are rejected so a typo in a manifest fails loudly instead of
//! being ignored.

use std::path::Path;
use std::path::PathBuf;

use semver::{Version, VersionReq};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Pack name. Must match the folder name.
    pub pack: String,
    pub version: Version,
    /// ISO 3166-1 alpha-2 country code, uppercase.
    pub country: String,
    /// Engine versions this pack works with.
    pub fita: VersionReq,
    /// Dictionary of country names in the pack's languages, such as
    /// `España` or `Spain`, to ISO 3166-1 alpha-2 codes. Fita reads the
    /// country of each record with it, to pick the pack of that country.
    #[serde(default)]
    pub countries: Option<PathBuf>,
    #[serde(default)]
    pub extends: Extends,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extends {
    pub tax_id: Option<TaxId>,
    pub company_name: Option<CompanyName>,
    pub person_name: Option<PersonName>,
    pub address: Option<Address>,
    pub phone: Option<Phone>,
    pub iban: Option<ValueFunctions>,
    /// BIC, also called SWIFT code.
    pub bic: Option<ValueFunctions>,
    /// Amounts of money.
    pub amount: Option<ValueFunctions>,
    /// Calendar dates.
    pub date: Option<ValueFunctions>,
}

/// The functions a manifest names for one attribute type.
struct Named<'a> {
    attribute_type: &'static str,
    normalizer: Option<&'a str>,
    validator: Option<&'a str>,
    claim: Option<&'a str>,
}

impl<'a> Named<'a> {
    fn of(attribute_type: &'static str, functions: &'a Option<ValueFunctions>) -> Option<Self> {
        functions.as_ref().map(|f| Named {
            attribute_type,
            normalizer: f.normalizer.as_deref(),
            validator: f.validator.as_deref(),
            claim: f.claim.as_deref(),
        })
    }
}

/// The functions a pack names for an attribute type that needs nothing else,
/// such as `iban`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueFunctions {
    /// Name of a registered normalizer. Runs before the validator.
    #[serde(default)]
    pub normalizer: Option<String>,
    /// Name of a registered validator.
    #[serde(default)]
    pub validator: Option<String>,
    /// Name of a registered claim: values it claims go to this pack when a
    /// project lists several packs for the attribute type.
    #[serde(default)]
    pub claim: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaxId {
    /// Name of a registered validator, such as `es_tax_id`.
    pub validator: String,
    /// Name of a registered normalizer that runs before the validator.
    #[serde(default)]
    pub normalizer: Option<String>,
    #[serde(default)]
    pub strip_prefix: Vec<String>,
    /// Name of a registered claim: values it claims go to this pack when a
    /// project lists several packs for the attribute type.
    #[serde(default)]
    pub claim: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompanyName {
    /// Dictionary of legal forms, such as `SOCIEDAD LIMITADA` to `SL`.
    /// Fita looks for them at the end of a name.
    pub legal_forms: Option<PathBuf>,
    /// Dictionary of words left out of the core of a name, such as `DE`,
    /// with an empty canonical value.
    pub stopwords: Option<PathBuf>,
    /// Dictionary of abbreviations expanded in the core of a name, such as
    /// `HNOS` to `HERMANOS`.
    #[serde(default)]
    pub abbreviations: Option<PathBuf>,
    /// Canonical legal forms also found at the start of a name, such as
    /// `FUNDACION`. Each must be a canonical value of `legal_forms`.
    #[serde(default)]
    pub leading_legal_forms: Vec<String>,
    /// The word `&` stands for, such as `Y`.
    #[serde(default)]
    pub ampersand: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonName {
    /// Dictionary of given names of several words, such as `MARIA JOSE`,
    /// with an empty canonical. The longest one that starts a name is its
    /// given name; otherwise it is the first word.
    #[serde(default)]
    pub compound_given_names: Option<PathBuf>,
    /// Words left out of the initials, such as `DE`.
    #[serde(default)]
    pub particles: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Address {
    /// Dictionary of street types, such as `AVDA` to `AVENIDA`.
    pub street_types: Option<PathBuf>,
    pub postcode: Option<Postcode>,
    /// Dictionary of words that start the rest of an address after the
    /// street and number, such as `PISO` or `BAJO`, with an empty canonical.
    #[serde(default)]
    pub rest_markers: Option<PathBuf>,
    /// Words written before a street number, such as `NUM`, dropped from it.
    #[serde(default)]
    pub number_markers: Vec<String>,
    /// Words that link a street type to its name, such as `DE LA`, dropped
    /// from the start of the name. One ending in `'`, such as `D'`, is also
    /// dropped when it is joined to the name.
    #[serde(default)]
    pub street_prefixes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Postcode {
    /// Shape of a postcode. Only a fixed number of digits is supported,
    /// written `^[0-9]{5}$`.
    pub pattern: String,
    /// Dictionary of the first two digits of a postcode to the province.
    pub province_from_prefix: Option<PathBuf>,
}

impl Postcode {
    /// The number of digits of a postcode, or `None` when `pattern` is not
    /// `^[0-9]{N}$` (or `^\d{N}$`).
    pub fn digits(&self) -> Option<usize> {
        let inner = self
            .pattern
            .strip_prefix("^[0-9]{")
            .or_else(|| self.pattern.strip_prefix("^\\d{"))?
            .strip_suffix("}$")?;
        inner
            .parse()
            .ok()
            .filter(|digits| (2..=10).contains(digits))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phone {
    /// Name of a registered normalizer, such as `es_phone`, that writes the
    /// number in its canonical form. Runs before the validator.
    #[serde(default)]
    pub normalizer: Option<String>,
    /// Name of a registered validator, such as `es_phone`.
    #[serde(default)]
    pub validator: Option<String>,
    /// Name of a registered claim: values it claims go to this pack when a
    /// project lists several packs for the attribute type.
    #[serde(default)]
    pub claim: Option<String>,
    /// ISO 3166-1 alpha-2 region that numbers without a country code belong to.
    pub default_region: String,
}

impl Manifest {
    /// The functions named for every attribute type that has any. A new
    /// attribute type with functions is one more line here.
    fn named(&self) -> Vec<Named<'_>> {
        let ext = &self.extends;
        let value = Named::of;
        [
            ext.tax_id.as_ref().map(|f| Named {
                attribute_type: "tax_id",
                normalizer: f.normalizer.as_deref(),
                validator: Some(f.validator.as_str()),
                claim: f.claim.as_deref(),
            }),
            ext.phone.as_ref().map(|f| Named {
                attribute_type: "phone",
                normalizer: f.normalizer.as_deref(),
                validator: f.validator.as_deref(),
                claim: f.claim.as_deref(),
            }),
            value("iban", &ext.iban),
            value("bic", &ext.bic),
            value("amount", &ext.amount),
            value("date", &ext.date),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Every validator the manifest names, as (attribute type, function name).
    pub fn validators(&self) -> Vec<(&'static str, &str)> {
        self.named()
            .into_iter()
            .filter_map(|named| named.validator.map(|name| (named.attribute_type, name)))
            .collect()
    }

    /// Every normalizer the manifest names, as (attribute type, function name).
    pub fn normalizers(&self) -> Vec<(&'static str, &str)> {
        self.named()
            .into_iter()
            .filter_map(|named| named.normalizer.map(|name| (named.attribute_type, name)))
            .collect()
    }

    /// Every claim the manifest names, as (attribute type, function name).
    pub fn claims(&self) -> Vec<(&'static str, &str)> {
        self.named()
            .into_iter()
            .filter_map(|named| named.claim.map(|name| (named.attribute_type, name)))
            .collect()
    }

    /// Every dictionary path the manifest references, relative to the pack root.
    pub fn dictionaries(&self) -> Vec<&Path> {
        let ext = &self.extends;
        let company = ext.company_name.as_ref();
        let address = ext.address.as_ref();
        let province = address
            .and_then(|a| a.postcode.as_ref())
            .and_then(|p| p.province_from_prefix.as_deref());

        [
            self.countries.as_deref(),
            company.and_then(|c| c.legal_forms.as_deref()),
            company.and_then(|c| c.stopwords.as_deref()),
            company.and_then(|c| c.abbreviations.as_deref()),
            ext.person_name
                .as_ref()
                .and_then(|p| p.compound_given_names.as_deref()),
            address.and_then(|a| a.street_types.as_deref()),
            address.and_then(|a| a.rest_markers.as_deref()),
            province,
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}
