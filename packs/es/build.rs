//! Turns `data/banks.csv` into sorted tables compiled into the crate, so the
//! functions need no files at run time. Fails the build on any row that breaks
//! the format in `data/SOURCES.md`. Also embeds the pack's manifest and
//! dictionaries, see `write_bundle`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const BANKS: &str = "data/banks.csv";
const HEADER: &str = "bank_code,bic,name";

fn main() {
    println!("cargo::rerun-if-changed={BANKS}");
    let crate_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let text = fs::read_to_string(crate_dir.join(BANKS)).expect("data/banks.csv is readable");

    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some(HEADER),
        "{BANKS}: header must be `{HEADER}`"
    );
    let mut previous: Option<(String, String)> = None;
    let mut codes = BTreeSet::new();
    let mut institutions = BTreeSet::new();
    for (index, line) in lines.enumerate() {
        let at = format!("{BANKS}:{}", index + 2);
        // The name is last and may hold commas, so only the first two split.
        let mut fields = line.splitn(3, ',');
        let code = fields.next().unwrap_or_default();
        let bic = fields.next().unwrap_or_default();
        assert!(fields.next().is_some(), "{at}: expected 3 columns");
        assert!(
            code.len() == 4 && code.bytes().all(|b| b.is_ascii_digit()),
            "{at}: bank code `{code}` must be 4 digits"
        );
        let bic_shaped = matches!(bic.len(), 8 | 11)
            && bic
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
        assert!(
            bic.is_empty() || bic_shaped,
            "{at}: BIC `{bic}` must be empty or 8 or 11 uppercase letters and digits"
        );
        let row = (code.to_string(), bic.to_string());
        assert!(
            previous.as_ref().is_none_or(|previous| *previous < row),
            "{at}: rows must be sorted by code and BIC, without repeats"
        );
        codes.insert(code.to_string());
        if !bic.is_empty() {
            institutions.insert(bic[..8].to_string());
        }
        previous = Some(row);
    }

    let mut code = String::new();
    writeln!(code, "/// Every bank code, sorted.").unwrap();
    writeln!(
        code,
        "const BANK_CODES: &[&str] = &{:?};",
        Vec::from_iter(&codes)
    )
    .unwrap();
    writeln!(
        code,
        "/// The institution (first 8 characters) of every BIC, sorted."
    )
    .unwrap();
    writeln!(
        code,
        "const INSTITUTIONS: &[&str] = &{:?};",
        Vec::from_iter(&institutions)
    )
    .unwrap();
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo"));
    fs::write(out.join("banks.rs"), code).expect("OUT_DIR is writable");
    write_bundle(&crate_dir, &out);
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
