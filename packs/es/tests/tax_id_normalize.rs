//! The `es_tax_id` normalizer: old formats become the canonical 9 characters.

use fita_pack_es::tax_id::normalize;

#[test]
fn dnis_get_back_their_leading_zeros() {
    assert_eq!(normalize("1234567L"), "01234567L");
    assert_eq!(normalize("123456S"), "00123456S");
    assert_eq!(normalize("1R"), "00000001R");
}

#[test]
fn old_nies_lose_their_extra_zero() {
    assert_eq!(normalize("X01234567L"), "X1234567L");
    assert_eq!(normalize("Z00000000M"), "Z0000000M");
}

#[test]
fn canonical_and_unknown_values_are_unchanged() {
    for value in [
        "12345678Z",
        "X1234567L",
        "B12345674",
        "Q1234567D",
        "12345678",
        "X12345678L",
        "B123456",
        "HELLO",
        "",
    ] {
        assert_eq!(normalize(value), value, "{value}");
    }
}

#[test]
fn normalizing_twice_changes_nothing() {
    for value in ["1234567L", "X01234567L", "12345678Z", "1R", "12345678"] {
        let once = normalize(value);
        assert_eq!(normalize(&once), once, "{value}");
    }
}
