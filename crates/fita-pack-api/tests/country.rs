//! ISO 3166-1 codes shared by every pack.

use fita_pack_api::country::{CODES, is_assigned};

#[test]
fn codes_are_sorted_unique_and_two_uppercase_letters() {
    assert!(CODES.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(
        CODES
            .iter()
            .all(|code| code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase()))
    );
    assert_eq!(CODES.len(), 250);
}

#[test]
fn only_assigned_codes() {
    for code in ["ES", "PT", "FR", "DE", "GB", "XK"] {
        assert!(is_assigned(code), "{code}");
    }
    for code in ["EA", "UK", "XX", "ZZ", "es", "E", ""] {
        assert!(!is_assigned(code), "{code}");
    }
}

#[test]
fn every_assigned_code_but_kosovo_has_its_alpha3() {
    use fita_pack_api::country::{ALPHA3, from_alpha3};
    assert!(ALPHA3.windows(2).all(|pair| pair[0].0 < pair[1].0));
    for code in CODES.iter().filter(|code| **code != "XK") {
        assert_eq!(
            ALPHA3.iter().filter(|(_, alpha2)| alpha2 == code).count(),
            1,
            "{code}"
        );
    }
    assert_eq!(ALPHA3.len(), CODES.len() - 1);
    for (alpha3, alpha2) in [("ESP", "ES"), ("USA", "US"), ("GBR", "GB"), ("DEU", "DE")] {
        assert_eq!(from_alpha3(alpha3), Some(alpha2));
    }
    assert_eq!(from_alpha3("XKX"), None);
    assert_eq!(from_alpha3("esp"), None);
}
