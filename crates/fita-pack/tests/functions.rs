//! The registry of pack functions stays in step with the `packs/` folder.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fita_pack::{MANIFEST_FILE, functions};

fn packs_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

fn registered() -> BTreeSet<&'static str> {
    functions::packs().iter().map(|pack| pack.pack).collect()
}

#[test]
fn every_pack_crate_is_registered() {
    for entry in std::fs::read_dir(packs_dir()).unwrap() {
        let path = entry.unwrap().path();
        if path.join("Cargo.toml").is_file() {
            let name = path.file_name().unwrap().to_str().unwrap();
            assert!(
                registered().contains(name),
                "packs/{name} has code but is not in PACKS of crates/fita-pack/src/functions.rs"
            );
        }
    }
}

#[test]
fn every_registered_pack_has_a_folder() {
    for name in registered() {
        assert!(
            packs_dir().join(name).join(MANIFEST_FILE).is_file(),
            "{name} is registered but packs/{name}/{MANIFEST_FILE} does not exist"
        );
    }
}

#[test]
fn function_names_start_with_their_pack_and_are_unique() {
    let mut normalizers = BTreeSet::new();
    let mut validators = BTreeSet::new();
    let mut claims = BTreeSet::new();
    for pack in functions::packs() {
        let prefix = format!("{}_", pack.pack);
        for function in pack.normalizers {
            let name = function.name;
            assert!(
                name.starts_with(&prefix),
                "normalizer {name} of {}",
                pack.pack
            );
            assert!(
                normalizers.insert(name),
                "normalizer {name} is registered twice"
            );
        }
        for function in pack.validators {
            let name = function.name;
            assert!(
                name.starts_with(&prefix),
                "validator {name} of {}",
                pack.pack
            );
            assert!(
                validators.insert(name),
                "validator {name} is registered twice"
            );
        }
        for function in pack.claims {
            let name = function.name;
            assert!(name.starts_with(&prefix), "claim {name} of {}", pack.pack);
            assert!(claims.insert(name), "claim {name} is registered twice");
        }
    }
}

#[test]
fn validators_declare_unique_lowercase_kinds() {
    for validator in functions::validators() {
        let mut seen = BTreeSet::new();
        for kind in (validator.kinds)() {
            assert!(
                !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
                "kind {kind:?} of {}",
                validator.name
            );
            assert!(seen.insert(kind), "kind {kind} of {} twice", validator.name);
        }
    }
}
