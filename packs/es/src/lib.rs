//! Functions of the Spain pack.

pub mod bank;
pub mod date;
pub mod money;
pub mod phone;
pub mod tax_id;

use bank::{bic, iban};
use fita_pack_api::{Bundle, ClaimFn, NormalizerFn, PackFunctions, ValidatorFn};

/// What this pack registers, by the names `pack.yaml` uses.
pub const FUNCTIONS: PackFunctions = PackFunctions {
    pack: "es",
    normalizers: &[
        NormalizerFn {
            name: "es_tax_id",
            normalize: tax_id::normalize,
        },
        NormalizerFn {
            name: "es_phone",
            normalize: phone::normalize,
        },
        NormalizerFn {
            name: "es_iban",
            normalize: iban::normalize,
        },
        NormalizerFn {
            name: "es_amount",
            normalize: money::normalize,
        },
        NormalizerFn {
            name: "es_date",
            normalize: date::normalize,
        },
    ],
    validators: &[
        ValidatorFn {
            name: "es_tax_id",
            kinds: tax_id::kinds,
            validate: tax_id::validate,
        },
        ValidatorFn {
            name: "es_phone",
            kinds: phone::kinds,
            validate: phone::validate,
        },
        ValidatorFn {
            name: "es_iban",
            kinds: iban::kinds,
            validate: iban::validate,
        },
        ValidatorFn {
            name: "es_bic",
            kinds: bic::kinds,
            validate: bic::validate,
        },
        ValidatorFn {
            name: "es_amount",
            kinds: money::kinds,
            validate: money::validate,
        },
        ValidatorFn {
            name: "es_date",
            kinds: date::kinds,
            validate: date::validate,
        },
    ],
    claims: &[
        ClaimFn {
            name: "es_phone",
            claims: phone::claims,
        },
        ClaimFn {
            name: "es_iban",
            claims: iban::claims,
        },
        ClaimFn {
            name: "es_bic",
            claims: bic::claims,
        },
        ClaimFn {
            name: "es_amount",
            claims: money::claims,
        },
        ClaimFn {
            name: "es_date",
            claims: date::claims,
        },
    ],
};

/// `pack.yaml` and the dictionaries of this pack, compiled in.
pub const BUNDLE: Bundle = Bundle {
    name: "es",
    files: include!(concat!(env!("OUT_DIR"), "/bundle_files.rs")),
};
