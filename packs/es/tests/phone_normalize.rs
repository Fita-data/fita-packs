//! `es_phone::normalize` on values as the engine passes them: digits, with a
//! leading `+` when the number was written with one.

use fita_pack_es::phone::normalize;

#[test]
fn national_numbers_get_the_spanish_country_code() {
    assert_eq!(normalize("600000001"), "+34600000001");
    assert_eq!(normalize("910000001"), "+34910000001");
}

#[test]
fn the_country_code_is_kept_in_any_form() {
    assert_eq!(normalize("+34600000001"), "+34600000001");
    assert_eq!(normalize("0034600000001"), "+34600000001");
    assert_eq!(normalize("34600000001"), "+34600000001");
}

#[test]
fn foreign_numbers_are_written_in_e164_but_not_changed() {
    assert_eq!(normalize("+33100000001"), "+33100000001");
    assert_eq!(normalize("0033100000001"), "+33100000001");
}

#[test]
fn numbers_of_the_wrong_length_are_still_read_as_national() {
    // The validator then reports the length.
    assert_eq!(normalize("60000001"), "+3460000001");
    assert_eq!(normalize("3460000001"), "+343460000001");
}

#[test]
fn values_that_are_not_numbers_are_returned_unchanged() {
    assert_eq!(normalize(""), "");
    assert_eq!(normalize("+"), "+");
    assert_eq!(normalize("6OO000001"), "6OO000001");
    assert_eq!(normalize("600+000"), "600+000");
}

#[test]
fn normalizing_twice_changes_nothing() {
    for value in [
        "600000001",
        "0034600000001",
        "34600000001",
        "+33100000001",
        "0033100000001",
        "12",
        "00",
    ] {
        let once = normalize(value);
        assert_eq!(normalize(&once), once, "{value}");
    }
}
