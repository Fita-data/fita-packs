//! Dictionary parsing and replacement.

use std::path::Path;

use fita_pack::{Dictionary, Result, normalize};

fn dict(csv: &str) -> Result<Dictionary> {
    Dictionary::from_reader(csv.as_bytes(), Path::new("test.csv"))
}

#[test]
fn normalize_uppercases_and_folds_accents() {
    assert_eq!(normalize("  plaça   de l'Àngel "), "PLAÇA DE L'ANGEL");
    assert_eq!(normalize("Rúa Peña"), "RUA PEÑA");
    assert_eq!(normalize(""), "");
}

#[test]
fn apply_prefers_longest_variant() {
    let d = dict("variant,canonical\nS.L.,SL\nSOCIEDAD LIMITADA,SL\nSOCIEDAD,SOC\n").unwrap();
    assert_eq!(
        d.apply("Talleres Inventados Sociedad Limitada"),
        "TALLERES INVENTADOS SL"
    );
    assert_eq!(d.apply("sociedad nueva"), "SOC NUEVA");
}

#[test]
fn apply_drops_words_with_empty_canonical() {
    let d = dict("variant,canonical\nDE,\nLA,\n").unwrap();
    assert_eq!(d.apply("Casa de la Prueba"), "CASA PRUEBA");
}

#[test]
fn rejects_wrong_header() {
    let err = dict("from,to\nA,B\n").unwrap_err();
    assert!(err.to_string().contains("header must be"), "{err}");
}

#[test]
fn rejects_duplicate_variant_after_normalizing() {
    let err = dict("variant,canonical\nRúa,CALLE\nRUA,CALLE\n").unwrap_err();
    assert!(err.to_string().contains("duplicate variant `RUA`"), "{err}");
}

#[test]
fn rejects_rows_with_wrong_column_count() {
    assert!(dict("variant,canonical\nA,B,C\n").is_err());
}
