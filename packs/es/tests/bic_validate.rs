//! The `es_bic` validator on values as the engine passes them: uppercase
//! letters and digits, with `XXX` added to a BIC that names no branch.

use fita_pack_api::codes::{FOREIGN_COUNTRY, UNKNOWN_BANK, UNKNOWN_FORMAT};
use fita_pack_es::bank::bic::{kinds, validate};

fn codes(value: &str) -> Vec<String> {
    validate(value, None)
        .warnings
        .into_iter()
        .map(|w| w.code)
        .collect()
}

#[test]
fn bics_of_spanish_banks_are_valid() {
    for value in ["CAIXESBBXXX", "BSCHESMMXXX", "BBVAESMMXXX", "CAIXESBB"] {
        assert!(codes(value).is_empty(), "{value}");
    }
}

#[test]
fn the_branch_is_not_checked() {
    assert!(codes("CAIXESBB123").is_empty());
    assert!(codes("BCOEESMMXXX").is_empty());
}

#[test]
fn a_spanish_bic_of_an_unknown_bank() {
    assert_eq!(codes("ZZZZESMMXXX"), [UNKNOWN_BANK]);
}

#[test]
fn bics_of_other_countries_get_a_warning() {
    for value in ["DEUTDEFFXXX", "BNPAFRPPXXX", "TOTAPTPLXXX"] {
        assert_eq!(codes(value), [FOREIGN_COUNTRY], "{value}");
    }
}

#[test]
fn a_foreign_bic_names_its_country() {
    for (value, country) in [("DEUTDEFFXXX", "DE"), ("TOTAPTPLXXX", "PT")] {
        let warning = &validate(value, None).warnings[0];
        assert_eq!(warning.country.as_deref(), Some(country), "{value}");
    }
    for value in ["ZZZZESMMXXX", "CAIXES"] {
        assert_eq!(validate(value, None).warnings[0].country, None, "{value}");
    }
}

#[test]
fn values_that_are_not_bics() {
    for value in ["CAIXES", "CAIXESBBXX", "12345678", "CAIX12BBXXX", ""] {
        assert_eq!(codes(value), [UNKNOWN_FORMAT], "{value}");
    }
}

#[test]
fn no_kinds() {
    assert!(kinds().is_empty());
    assert_eq!(validate("CAIXESBBXXX", None).kind, None);
}
