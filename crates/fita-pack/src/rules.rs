//! Checks a parsed manifest must pass before anything else is loaded.

use std::path::{Component, Path};

use crate::{Error, Manifest, Result, functions};

/// Returns what is wrong, or `None` when the rule holds.
type Rule = fn(&Manifest, folder: &str) -> Option<String>;

const RULES: &[Rule] = &[
    name_matches_folder,
    country_is_two_letters,
    functions_exist,
    dictionaries_are_inside_the_pack,
    postcodes_have_fixed_digits,
];

/// Fails with the first rule the manifest at `manifest_path` breaks.
pub(crate) fn check(manifest: &Manifest, folder: &str, manifest_path: &Path) -> Result<()> {
    for rule in RULES {
        if let Some(message) = rule(manifest, folder) {
            return Err(Error::invalid(manifest_path, message));
        }
    }
    Ok(())
}

fn postcodes_have_fixed_digits(manifest: &Manifest, _: &str) -> Option<String> {
    let address = manifest.extends.address.as_ref()?;
    let postcode = address.postcode.as_ref()?;
    postcode.digits().is_none().then(|| {
        format!(
            "postcode pattern `{}` is not supported; write a fixed number of digits, such as ^[0-9]{{5}}$",
            postcode.pattern
        )
    })
}

fn name_matches_folder(manifest: &Manifest, folder: &str) -> Option<String> {
    (manifest.pack != folder).then(|| {
        format!(
            "pack name `{}` does not match folder `{folder}`",
            manifest.pack
        )
    })
}

fn country_is_two_letters(manifest: &Manifest, _: &str) -> Option<String> {
    let country = &manifest.country;
    let valid = country.len() == 2 && country.bytes().all(|b| b.is_ascii_uppercase());
    (!valid).then(|| format!("country `{country}` must be two uppercase letters"))
}

fn functions_exist(manifest: &Manifest, _: &str) -> Option<String> {
    let normalizers = manifest.normalizers();
    let validators = manifest.validators();
    let claims = manifest.claims();
    missing("normalizer", &normalizers, &functions::normalizer_names())
        .or_else(|| missing("validator", &validators, &functions::validator_names()))
        .or_else(|| missing("claim", &claims, &functions::claim_names()))
}

/// The first function of one kind the manifest names but no pack declares.
fn missing(kind: &str, named: &[(&str, &str)], known: &[&str]) -> Option<String> {
    let (attribute, name) = named.iter().find(|(_, name)| !known.contains(name))?;
    Some(format!(
        "{attribute} {kind} `{name}` does not exist, expected one of: {}",
        known.join(", ")
    ))
}

fn dictionaries_are_inside_the_pack(manifest: &Manifest, _: &str) -> Option<String> {
    let outside = manifest.dictionaries().into_iter().find(|path| {
        !path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
    })?;
    Some(format!(
        "dictionary `{}` must be a relative path inside the pack",
        outside.display()
    ))
}
