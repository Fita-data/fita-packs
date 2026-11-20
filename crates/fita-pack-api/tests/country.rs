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
