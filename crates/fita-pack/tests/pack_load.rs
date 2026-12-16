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

#[test]
fn country_names_map_to_assigned_codes() {
    let manifest = MANIFEST.replace(
        "fita: \">=0.1, <0.3\"",
        "fita: \">=0.1, <0.3\"\ncountries: dictionaries/countries.csv",
    );
    let tmp = write_pack(&manifest, Some("variant,canonical\nC/,CALLE\n"));
    let countries = tmp.path().join("xx/dictionaries/countries.csv");
    fs::write(&countries, "variant,canonical\nEspaña,ES\nReino Unido,GB\n").unwrap();
    let pack = Pack::load(tmp.path().join("xx")).unwrap();
    assert_eq!(pack.countries().unwrap().get("españa"), Some("ES"));

    fs::write(&countries, "variant,canonical\nReino Unido,UK\n").unwrap();
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    assert!(
        err.to_string()
            .contains("`REINO UNIDO` maps to `UK`, which is not an ISO 3166-1 alpha-2 code"),
        "{err}"
    );
}

#[test]
fn the_bundled_packs_name_countries_in_their_languages() {
    let es = Pack::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/es")).unwrap();
    let us = Pack::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../packs/us")).unwrap();
    for (pack, name, code) in [
        (&es, "España", "ES"),
        (&es, "Espanya", "ES"),
        (&es, "Espainia", "ES"),
        (&es, "Estados Unidos", "US"),
        (&es, "méxico", "MX"),
        (&us, "Spain", "ES"),
        (&us, "United States of America", "US"),
        (&us, "UK", "GB"),
    ] {
        assert_eq!(pack.countries().unwrap().get(name), Some(code), "{name}");
    }
}

#[test]
fn leading_legal_forms_must_be_legal_forms() {
    let manifest = MANIFEST.replace(
        "extends:\n",
        "extends:\n  company_name:\n    legal_forms: dictionaries/legal_forms.csv\n    leading_legal_forms: [FUNDACION]\n    ampersand: Y\n",
    );
    let tmp = write_pack(&manifest, Some("variant,canonical\n"));
    let forms = tmp.path().join("xx/dictionaries/legal_forms.csv");
    fs::write(&forms, "variant,canonical\nFUNDACION,FUNDACION\nSL,SL\n").unwrap();
    let pack = Pack::load(tmp.path().join("xx")).unwrap();
    let company = pack.manifest.extends.company_name.clone().unwrap();
    assert_eq!(company.ampersand.as_deref(), Some("Y"));
    let legal_forms = pack.dictionary_at(company.legal_forms.as_deref()).unwrap();
    assert_eq!(legal_forms.get("sl"), Some("SL"));

    fs::write(&forms, "variant,canonical\nSL,SL\n").unwrap();
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    assert!(
        err.to_string()
            .contains("leading_legal_forms: `FUNDACION` is not a canonical value of legal_forms"),
        "{err}"
    );
}

#[test]
fn postcodes_are_a_fixed_number_of_digits() {
    let with_pattern = |pattern: &str| {
        MANIFEST.replace(
            "    street_types: dictionaries/street_types.csv\n",
            &format!(
                "    street_types: dictionaries/street_types.csv\n    postcode: {{ pattern: \"{pattern}\" }}\n"
            ),
        )
    };
    let tmp = write_pack(&with_pattern("^[0-9]{5}$"), Some("variant,canonical\n"));
    let pack = Pack::load(tmp.path().join("xx")).unwrap();
    let address = pack.manifest.extends.address.unwrap();
    assert_eq!(address.postcode.unwrap().digits(), Some(5));

    let tmp = write_pack(
        &with_pattern("^[A-Z]{2}[0-9]+$"),
        Some("variant,canonical\n"),
    );
    let err = Pack::load(tmp.path().join("xx")).unwrap_err();
    assert!(
        err.to_string()
            .contains("postcode pattern `^[A-Z]{2}[0-9]+$` is not supported"),
        "{err}"
    );
}
