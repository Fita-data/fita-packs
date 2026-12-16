//! Loader and validator for Fita country packs.
//!
//! A pack is a folder with a `pack.yaml` manifest, a set of CSV dictionaries
//! and optional functions. See `docs/PACK_FORMAT.md` for the format.

mod bundled;
mod dictionary;
mod email;
mod error;
mod files;
pub mod functions;
mod manifest;
mod pack;
mod rules;

pub use bundled::{Bundle, bundled, bundles};
pub use dictionary::{Dictionary, normalize};
pub use email::free_email_domains;
pub use error::{Error, Result};
pub use files::{Folder, PackFiles};
pub use fita_pack_api::country;
pub use fita_pack_api::{
    Claim, ClaimFn, Normalizer, NormalizerFn, PackFunctions, Validation, Validator, ValidatorFn,
    Warning, codes,
};
pub use manifest::{
    Address, CompanyName, Extends, Manifest, PersonName, Phone, Postcode, TaxId, ValueFunctions,
};
pub use pack::{MANIFEST_FILE, Pack};
