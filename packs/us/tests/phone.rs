//! `us_phone` on values as the engine passes them. Numbers are made up.

use fita_pack_api::codes::{FOREIGN_COUNTRY, INVALID_LENGTH, UNEXPECTED_KIND, UNKNOWN_FORMAT};
use fita_pack_us::phone::{claims, kinds, normalize, validate};

fn check(value: &str) -> (Option<&'static str>, Vec<String>) {
    let validation = validate(&normalize(value), None);
    let codes = validation.warnings.into_iter().map(|w| w.code).collect();
    (validation.kind, codes)
}

#[test]
fn national_forms_are_written_in_e164() {
    for value in [
        "2125550123",
        "12125550123",
        "+12125550123",
        "01112125550123",
    ] {
        assert_eq!(normalize(value), "+12125550123", "{value}");
    }
    assert_eq!(normalize("01134600000001"), "+34600000001");
    assert_eq!(normalize("+34600000001"), "+34600000001");
    assert_eq!(normalize(""), "");
    for value in ["2125550123", "01134600000001", "5550123"] {
        let once = normalize(value);
        assert_eq!(normalize(&once), once, "{value}");
    }
}

#[test]
fn the_area_code_decides_the_kind() {
    assert_eq!(kinds(), ["geographic", "personal", "toll_free", "premium"]);
    assert_eq!(check("2125550123"), (Some("geographic"), vec![]));
    assert_eq!(check("5005550123"), (Some("personal"), vec![]));
    assert_eq!(check("8005550123"), (Some("toll_free"), vec![]));
    assert_eq!(check("9005550123"), (Some("premium"), vec![]));
}

#[test]
fn exchanges_and_lengths_must_be_in_use() {
    assert_eq!(check("2121550123").1, [UNKNOWN_FORMAT]);
    assert_eq!(check("9836550123").1, [UNKNOWN_FORMAT]);
    assert_eq!(check("9832550123").1, Vec::<String>::new());
    assert_eq!(check("212555012").1, [INVALID_LENGTH]);
    assert_eq!(
        check("9995550123"),
        (None, vec![UNKNOWN_FORMAT.to_string()])
    );
}

#[test]
fn other_countries_of_the_plan_name_their_country() {
    for (value, country) in [
        ("+14165550123", Some("CA")),
        ("+17875550123", Some("PR")),
        ("+34600000001", None),
    ] {
        let warnings = validate(value, None).warnings;
        assert_eq!(warnings[0].code, FOREIGN_COUNTRY, "{value}");
        assert_eq!(warnings[0].country.as_deref(), country, "{value}");
    }
}

#[test]
fn with_kinds_only_those_are_accepted() {
    let toll_free: &[&str] = &["toll_free"];
    assert!(
        validate("+18005550123", Some(toll_free))
            .warnings
            .is_empty()
    );
    assert_eq!(
        validate("+12125550123", Some(toll_free)).warnings[0].code,
        UNEXPECTED_KIND
    );
}

#[test]
fn only_us_numbers_are_claimed() {
    assert!(claims("+12125550123"));
    assert!(claims("+18005550123"));
    // Canada shares +1; numbers without a country code say nothing.
    assert!(!claims("+14165550123"));
    assert!(!claims("2125550123"));
    assert!(!claims("+34600000001"));
    assert!(!claims("+1"));
}
