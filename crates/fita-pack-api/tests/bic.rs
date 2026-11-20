//! ISO 9362 checks shared by every pack.

use fita_pack_api::bic::{country, institution};

#[test]
fn country_needs_the_shape_of_a_bic() {
    assert_eq!(country("CAIXESBBXXX"), Some("ES"));
    assert_eq!(country("CAIXESBB"), Some("ES"));
    assert_eq!(country("BCOEESMM060"), Some("ES"));
    assert_eq!(country("DEUTDEFF"), Some("DE"));
    assert_eq!(country("CAIXES"), None);
    assert_eq!(country("CAIXESBBX"), None);
    assert_eq!(country("CAIX12BBXXX"), None);
    assert_eq!(country("caixesbbxxx"), None);
    // `EA` and `UK` are not assigned country codes.
    assert_eq!(country("CAIXEABBXXX"), None);
    assert_eq!(country("BARCUK22"), None);
}

#[test]
fn the_institution_leaves_out_the_branch() {
    assert_eq!(institution("BCOEESMM060"), Some("BCOEESMM"));
    assert_eq!(institution("CAIXESBB"), Some("CAIXESBB"));
    assert_eq!(institution("CAIXES"), None);
}
