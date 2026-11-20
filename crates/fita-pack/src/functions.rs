//! Functions that a manifest can name, gathered from every pack with code.

use crate::{Claim, ClaimFn, Normalizer, NormalizerFn, PackFunctions, ValidatorFn};

/// One entry per pack crate under `packs/`. Packs with only data need none.
/// The `functions` tests fail if a pack crate is missing here.
const PACKS: &[PackFunctions] = &[fita_pack_es::FUNCTIONS, fita_pack_us::FUNCTIONS];

/// What every pack with code registers.
pub fn packs() -> &'static [PackFunctions] {
    PACKS
}

/// Every normalizer of every pack.
pub fn normalizers() -> Vec<NormalizerFn> {
    PACKS
        .iter()
        .flat_map(|pack| pack.normalizers.iter().copied())
        .collect()
}

/// Every validator of every pack, with the kinds it reports.
pub fn validators() -> Vec<ValidatorFn> {
    PACKS
        .iter()
        .flat_map(|pack| pack.validators.iter().copied())
        .collect()
}

/// The normalizer called `name`, if there is one.
pub fn normalizer(name: &str) -> Option<Normalizer> {
    normalizers()
        .into_iter()
        .find(|function| function.name == name)
        .map(|function| function.normalize)
}

/// The validator called `name`, if there is one.
pub fn validator(name: &str) -> Option<ValidatorFn> {
    validators()
        .into_iter()
        .find(|function| function.name == name)
}

/// Every claim of every pack.
pub fn claims() -> Vec<ClaimFn> {
    PACKS
        .iter()
        .flat_map(|pack| pack.claims.iter().copied())
        .collect()
}

/// The claim called `name`, if there is one.
pub fn claim(name: &str) -> Option<Claim> {
    claims()
        .into_iter()
        .find(|function| function.name == name)
        .map(|function| function.claims)
}

/// Names of every claim, for error messages.
pub fn claim_names() -> Vec<&'static str> {
    claims().iter().map(|function| function.name).collect()
}

/// Names of every normalizer, for error messages.
pub fn normalizer_names() -> Vec<&'static str> {
    normalizers().iter().map(|function| function.name).collect()
}

/// Names of every validator, for error messages.
pub fn validator_names() -> Vec<&'static str> {
    validators().iter().map(|function| function.name).collect()
}
