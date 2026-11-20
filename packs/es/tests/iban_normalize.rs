//! `es_iban::normalize` on values as the engine passes them: uppercase letters
//! and digits. Account numbers are made up.

use fita_pack_es::bank::iban::normalize;

#[test]
fn a_spanish_account_number_becomes_an_iban() {
    assert_eq!(
        normalize("21000001050000000001"),
        "ES2121000001050000000001"
    );
    // Wrong control digits are kept for the validator to report.
    assert_eq!(
        normalize("21000001060000000001"),
        "ES5621000001060000000001"
    );
}

#[test]
fn anything_else_is_returned_unchanged() {
    for value in [
        "ES2121000001050000000001",
        "DE36100100100000000001",
        "2100000105000000000",
        "210000010500000000012",
        "NOTANIBAN",
        "",
    ] {
        assert_eq!(normalize(value), value);
    }
}

#[test]
fn normalizing_twice_changes_nothing() {
    let once = normalize("21000001050000000001");
    assert_eq!(normalize(&once), once);
}
