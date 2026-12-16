//! Functions of the United States pack.

pub mod date;
pub mod money;
pub mod phone;

use fita_pack_api::{Bundle, ClaimFn, NormalizerFn, PackFunctions, ValidatorFn};

/// What this pack registers, by the names `pack.yaml` uses.
pub const FUNCTIONS: PackFunctions = PackFunctions {
    pack: "us",
    normalizers: &[
        NormalizerFn {
            name: "us_phone",
            normalize: phone::normalize,
        },
        NormalizerFn {
            name: "us_amount",
            normalize: money::normalize,
        },
        NormalizerFn {
            name: "us_date",
            normalize: date::normalize,
        },
    ],
    validators: &[
        ValidatorFn {
            name: "us_phone",
            kinds: phone::kinds,
            validate: phone::validate,
        },
        ValidatorFn {
            name: "us_amount",
            kinds: money::kinds,
            validate: money::validate,
        },
        ValidatorFn {
            name: "us_date",
            kinds: date::kinds,
            validate: date::validate,
        },
    ],
    claims: &[
        ClaimFn {
            name: "us_phone",
            claims: phone::claims,
        },
        ClaimFn {
            name: "us_amount",
            claims: money::claims,
        },
        ClaimFn {
            name: "us_date",
            claims: date::claims,
        },
    ],
};

/// `pack.yaml` and the dictionaries of this pack, compiled in.
pub const BUNDLE: Bundle = Bundle {
    name: "us",
    files: include!(concat!(env!("OUT_DIR"), "/bundle_files.rs")),
};
