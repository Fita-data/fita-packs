//! The register of Spanish banks, from `data/banks.csv` (see
//! `data/SOURCES.md`), compiled in by `build.rs` as sorted tables.

include!(concat!(env!("OUT_DIR"), "/banks.rs"));

/// Whether `code`, the 4 digits after the check digits of an IBAN, is the
/// code of a Spanish bank.
pub(crate) fn has_code(code: &str) -> bool {
    BANK_CODES.binary_search(&code).is_ok()
}

/// Whether `institution`, the first 8 characters of a BIC, is a Spanish bank.
pub(crate) fn has_institution(institution: &str) -> bool {
    INSTITUTIONS.binary_search(&institution).is_ok()
}
