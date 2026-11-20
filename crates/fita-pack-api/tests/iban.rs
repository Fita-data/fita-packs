//! ISO 13616 checks shared by every pack. Test values are made up.

use fita_pack_api::iban::{check_digits, country, has_valid_check_digits};

#[test]
fn country_needs_the_shape_of_an_iban() {
    assert_eq!(country("ES2121000001050000000001"), Some("ES"));
    assert_eq!(country("FR7630001007941234567890185"), Some("FR"));
    assert_eq!(country("NO9386011117947"), Some("NO"));
    // Too short, lowercase, no check digits, separators.
    assert_eq!(country("ES21210000010"), None);
    assert_eq!(country("es2121000001050000000001"), None);
    assert_eq!(country("ESXX21000001050000000001"), None);
    assert_eq!(country("ES21 2100 0001 0500 0000 0001"), None);
    assert_eq!(country(""), None);
    // `XX` is not an assigned country code.
    assert_eq!(country("XX2121000001050000000001"), None);
}

#[test]
fn check_digits_use_mod_97() {
    assert!(has_valid_check_digits("ES2121000001050000000001"));
    assert!(has_valid_check_digits("FR7630001007941234567890185"));
    assert!(has_valid_check_digits("GB82WEST12345698765432"));
    assert!(!has_valid_check_digits("ES2021000001050000000001"));
    assert!(!has_valid_check_digits("ES2121000001050000000002"));
    assert!(!has_valid_check_digits("not an iban"));
}

#[test]
fn check_digits_can_be_computed_from_the_account() {
    assert_eq!(
        check_digits("ES", "21000001050000000001").as_deref(),
        Some("21")
    );
    assert_eq!(
        check_digits("GB", "WEST12345698765432").as_deref(),
        Some("82")
    );
    assert_eq!(check_digits("ES", "2100-0001").as_deref(), None);
    assert_eq!(check_digits("es", "21000001050000000001").as_deref(), None);
}
