//! Turns `data/area_codes.csv` into sorted tables compiled into the crate, so
//! the functions need no files at run time. Fails the build on any row that
//! breaks the format in `data/SOURCES.md`. Also embeds the pack's manifest and
//! dictionaries, see `write_bundle`.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const AREA_CODES: &str = "data/area_codes.csv";
const HEADER: &str = "area_code,country,kind";
const KINDS: [&str; 4] = ["geographic", "personal", "toll_free", "premium"];

fn main() {
    println!("cargo::rerun-if-changed={AREA_CODES}");
    let crate_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let text =
        fs::read_to_string(crate_dir.join(AREA_CODES)).expect("data/area_codes.csv is readable");

    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some(HEADER),
        "{AREA_CODES}: header must be `{HEADER}`"
    );
    let mut us = Vec::new();
    let mut other = Vec::new();
    let mut previous = String::new();
    for (index, line) in lines.enumerate() {
        let at = format!("{AREA_CODES}:{}", index + 2);
        let fields: Vec<&str> = line.split(',').collect();
        let [code, country, kind] = fields[..] else {
            panic!("{at}: expected 3 columns");
        };
        let shaped = code.len() == 3
            && code.bytes().all(|b| b.is_ascii_digit())
            && !code.starts_with(['0', '1']);
        assert!(
            shaped,
            "{at}: area code `{code}` must be 3 digits, not starting with 0 or 1"
        );
        assert!(
            code > previous.as_str(),
            "{at}: rows must be sorted, without repeats"
        );
        assert!(
            country.len() == 2 && country.bytes().all(|b| b.is_ascii_uppercase()),
            "{at}: country `{country}` must be two uppercase letters"
        );
        if country == "US" {
            assert!(
                KINDS.contains(&kind),
                "{at}: kind `{kind}` must be one of {KINDS:?}"
            );
            us.push((code, kind));
        } else {
            assert!(kind.is_empty(), "{at}: only US area codes have a kind");
            other.push((code, country));
        }
        previous = code.to_string();
    }

    let mut out = String::new();
    writeln!(
        out,
        "/// Every US area code and the kind of its numbers, sorted."
    )
    .unwrap();
    writeln!(out, "const US_AREA_CODES: &[(&str, &str)] = &{us:?};").unwrap();
    writeln!(
        out,
        "/// Every area code of another country that shares `+1`, sorted."
    )
    .unwrap();
    writeln!(out, "const OTHER_AREA_CODES: &[(&str, &str)] = &{other:?};").unwrap();
    let dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo"));
    fs::write(dir.join("area_codes.rs"), out).expect("OUT_DIR is writable");
    write_bundle(&crate_dir, &dir);
}

/// Writes `bundle_files.rs`: `pack.yaml` and every CSV file of
/// `dictionaries/`, embedded from this crate's own folder so they travel in the
/// published package.
fn write_bundle(crate_dir: &Path, out: &Path) {
    println!("cargo::rerun-if-changed=pack.yaml");
    println!("cargo::rerun-if-changed=dictionaries");
    let mut files = vec!["pack.yaml".to_string()];
    let dictionaries = crate_dir.join("dictionaries");
    if dictionaries.is_dir() {
        let mut names: Vec<String> = fs::read_dir(&dictionaries)
            .expect("dictionaries/ is readable")
            .map(|entry| entry.expect("readable folder entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "csv"))
            .map(|path| {
                let name = path.file_name().and_then(|name| name.to_str());
                format!("dictionaries/{}", name.expect("file names are UTF-8"))
            })
            .collect();
        names.sort();
        files.extend(names);
    }
    let mut code = String::from("&[\n");
    for file in files {
        writeln!(
            code,
            "    ({file:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{file}\"))),"
        )
        .unwrap();
    }
    code.push_str("]\n");
    fs::write(out.join("bundle_files.rs"), code).expect("OUT_DIR is writable");
}
