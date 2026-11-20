//! Loading a pack folder: what passes and what fails, and why.

use std::fs;

use fita_pack::{Error, MANIFEST_FILE, Pack};

const MANIFEST: &str = r#"
pack: xx
version: 0.1.0
country: XX
fita: ">=0.1, <0.3"
extends:
  address:
    street_types: dictionaries/street_types.csv
"#;

fn write_pack(manifest: &str, dict: Option<&str>) -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("xx");
    fs::create_dir_all(root.join("dictionaries")).unwrap();
    fs::write(root.join(MANIFEST_FILE), manifest).unwrap();
    if let Some(dict) = dict {
        fs::write(root.join("dictionaries/street_types.csv"), dict).unwrap();
    }
    tmp
}

#[test]
fn loads_valid_pack() {
    let tmp = write_pack(MANIFEST, Some("variant,canonical\nC/,CALLE\n"));
    let pack = Pack::load(tmp.path().join("xx")).unwrap();
    assert_eq!(pack.manifest.pack, "xx");
    assert_eq!(pack.dictionary("street_types").unwrap().len(), 1);
}

#[test]
fn fails_on_missing_dictionary() {
    let tmp = write_pack(MANIFEST, None);
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    assert!(matches!(err, Error::Io { .. }), "{err}");
}

#[test]
fn fails_on_bad_dictionary_header() {
    let tmp = write_pack(MANIFEST, Some("from,to\nC/,CALLE\n"));
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    assert!(err.to_string().contains("header must be"), "{err}");
}

#[test]
fn fails_on_unknown_key() {
    let manifest = MANIFEST.replace("country: XX", "country: XX\ncolour: blue");
    let tmp = write_pack(&manifest, Some("variant,canonical\n"));
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    assert!(matches!(err, Error::Yaml { .. }), "{err}");
}

#[test]
fn fails_when_name_does_not_match_folder() {
    let manifest = MANIFEST.replace("pack: xx", "pack: yy");
    let tmp = write_pack(&manifest, Some("variant,canonical\n"));
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    assert!(err.to_string().contains("does not match folder"), "{err}");
}

#[test]
fn fails_on_dictionary_outside_pack() {
    let manifest = MANIFEST.replace("dictionaries/street_types.csv", "../street_types.csv");
    let tmp = write_pack(&manifest, None);
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    assert!(err.to_string().contains("inside the pack"), "{err}");
}

#[test]
fn fails_on_unknown_validator() {
    let manifest = MANIFEST.replace("extends:\n", "extends:\n  tax_id: { validator: xx_nif }\n");
    let tmp = write_pack(&manifest, Some("variant,canonical\n"));
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("tax_id validator `xx_nif` does not exist, expected one of: ")
            && message.contains("es_tax_id"),
        "{message}"
    );
}

#[test]
fn fails_on_unknown_normalizer() {
    let manifest = MANIFEST.replace(
        "extends:\n",
        "extends:\n  tax_id: { normalizer: xx_pad, validator: es_tax_id }\n",
    );
    let tmp = write_pack(&manifest, Some("variant,canonical\n"));
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("tax_id normalizer `xx_pad` does not exist, expected one of: ")
            && message.contains("es_tax_id"),
        "{message}"
    );
}

#[test]
fn fails_on_unknown_phone_function() {
    for (phone, expected) in [
        (
            "{ validator: xx_phon, default_region: XX }",
            "phone validator `xx_phon` does not exist",
        ),
        (
            "{ normalizer: xx_phon, default_region: XX }",
            "phone normalizer `xx_phon` does not exist",
        ),
    ] {
        let manifest = MANIFEST.replace("extends:\n", &format!("extends:\n  phone: {phone}\n"));
        let tmp = write_pack(&manifest, Some("variant,canonical\n"));
        let err = Pack::load(tmp.path().join("xx")).unwrap_err();
        assert!(err.to_string().contains(expected), "{err}");
    }
}

#[test]
fn phone_functions_are_optional() {
    let manifest = MANIFEST.replace("extends:\n", "extends:\n  phone: { default_region: XX }\n");
    let tmp = write_pack(&manifest, Some("variant,canonical\n"));
    let pack = Pack::load(tmp.path().join("xx")).unwrap();
    let phone = pack.manifest.extends.phone.unwrap();
    assert_eq!((phone.normalizer, phone.validator), (None, None));
}
