//! Area codes from `data/area_codes.csv`, compiled in by `build.rs`.

include!(concat!(env!("OUT_DIR"), "/area_codes.rs"));

/// The kind of the numbers of a US area code, such as `toll_free`.
pub(super) fn us_kind(code: &str) -> Option<&'static str> {
    lookup(US_AREA_CODES, code)
}

/// The country of an area code of another country that shares `+1`.
pub(super) fn other_country(code: &str) -> Option<&'static str> {
    lookup(OTHER_AREA_CODES, code)
}

fn lookup(table: &[(&str, &'static str)], code: &str) -> Option<&'static str> {
    table
        .binary_search_by(|(entry, _)| (*entry).cmp(code))
        .ok()
        .map(|index| table[index].1)
}
