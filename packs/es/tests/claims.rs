//! What the Spain pack claims when a project lists several packs: only values
//! that say they are Spanish, after the home pack's normalizer.

use fita_pack_es::bank::{bic, iban};
use fita_pack_es::{money, phone};

#[test]
fn phones_with_the_spanish_country_code() {
    assert!(phone::claims("+34600000001"));
    assert!(!phone::claims("600000001"));
    assert!(!phone::claims("+12125550123"));
    assert!(!phone::claims("+351210000001"));
}

#[test]
fn ibans_and_bics_of_spain() {
    assert!(iban::claims("ES2121000001050000000001"));
    // A wrong check digit is still a Spanish IBAN, for this pack to judge.
    assert!(iban::claims("ES2021000001050000000001"));
    assert!(!iban::claims("DE36100100100000000001"));
    assert!(!iban::claims("21000001050000000001"));
    assert!(bic::claims("CAIXESBBXXX"));
    assert!(!bic::claims("DEUTDEFFXXX"));
}

#[test]
fn amounts_that_name_the_euro() {
    for value in ["1234.50 EUR", "5 €", "1.234,56 euros"] {
        assert!(money::claims(value), "{value}");
    }
    for value in ["1234.50", "1234.50 USD", "$5", "EUR"] {
        assert!(!money::claims(value), "{value}");
    }
}
