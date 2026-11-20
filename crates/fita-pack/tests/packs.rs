//! Loads every pack under `packs/` and runs its golden tests.
//!
//! A file `packs/<pack>/tests/<name>.csv` tests the dictionary whose file stem
//! is `<name>`, or the functions the pack names for the attribute type `<name>`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fita_pack::{Manifest, Pack, Validation, functions};

const TEST_HEADER: [&str; 3] = ["input", "expected", "warnings"];

fn packs_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

fn pack_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = std::fs::read_dir(packs_dir())
        .expect("packs/ directory is readable")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join(fita_pack::MANIFEST_FILE).is_file())
        .collect();
    roots.sort();
    roots
}

fn test_files(pack: &Pack) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(pack.root.join("tests")) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "csv"))
        .collect();
    files.sort();
    files
}

#[test]
fn every_pack_loads() {
    let roots = pack_roots();
    assert!(!roots.is_empty(), "no packs found in {:?}", packs_dir());
    for root in roots {
        if let Err(err) = Pack::load(&root) {
            panic!("{err}");
        }
    }
}

/// Rows of a golden file as (line, input, expected, warnings).
fn rows(file: &Path) -> Vec<(u64, String, String, String)> {
    let mut csv = csv::Reader::from_path(file).unwrap();
    let header = csv.headers().unwrap();
    assert!(
        header.iter().eq(TEST_HEADER),
        "{}: header must be `{}`",
        file.display(),
        TEST_HEADER.join(",")
    );
    csv.records()
        .map(|record| {
            let record = record.unwrap_or_else(|err| panic!("{}: {err}", file.display()));
            let line = record.position().map_or(0, |p| p.line());
            (
                line,
                record[0].to_string(),
                record[1].to_string(),
                record[2].to_string(),
            )
        })
        .collect()
}

/// Generic cleaning Fita does to a value of `attribute` before the pack's
/// steps. It must stay the same as `normalize_value` in `fita-normalize`;
/// Fita runs these golden files through its own code to check that it does.
fn engine_clean(attribute: &str, raw: &str) -> String {
    match attribute {
        // Uppercase ASCII letters and digits.
        "tax_id" => raw
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_uppercase())
            .collect(),
        // ASCII digits, and a `+` written before them.
        "phone" => {
            let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
            let plus_first = raw.chars().find(|c| *c == '+' || c.is_ascii_digit()) == Some('+');
            if plus_first && !digits.is_empty() {
                format!("+{digits}")
            } else {
                digits
            }
        }
        // ISO 13616 electronic format: uppercase letters and digits, without
        // the `IBAN` that starts the printed format.
        "iban" => {
            let clean: String = raw
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .map(|c| c.to_ascii_uppercase())
                .collect();
            match clean.strip_prefix("IBAN") {
                Some(rest) if !rest.is_empty() => rest.to_string(),
                _ => clean,
            }
        }
        // ISO 9362: uppercase letters and digits, and `XXX`, the primary
        // office, added to a BIC that names no branch.
        "bic" => {
            let clean: String = raw
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .map(|c| c.to_ascii_uppercase())
                .collect();
            let names_no_branch =
                clean.len() == 8 && clean.as_bytes()[4..6].iter().all(u8::is_ascii_uppercase);
            if names_no_branch {
                format!("{clean}XXX")
            } else {
                clean
            }
        }
        // Trimmed, with whitespace collapsed to single spaces.
        "amount" | "date" => raw.split_whitespace().collect::<Vec<_>>().join(" "),
        other => panic!("no engine cleaning for `{other}`, add it to engine_clean"),
    }
}

/// Prefixes the manifest strips from values of `attribute`.
fn strip_prefix<'a>(manifest: &'a Manifest, attribute: &str) -> &'a [String] {
    match (attribute, &manifest.extends.tax_id) {
        ("tax_id", Some(tax_id)) => &tax_id.strip_prefix,
        _ => &[],
    }
}

/// What Fita does to a value before validating it: generic cleaning, drop the
/// first prefix of the manifest that leaves something, then run the pack's
/// normalizer for `attribute`, if any. Empty values skip the pack functions.
fn engine_value(manifest: &Manifest, attribute: &str, raw: &str) -> String {
    let mut value = engine_clean(attribute, raw);
    for prefix in strip_prefix(manifest, attribute) {
        if let Some(rest) = value.strip_prefix(engine_clean(attribute, prefix).as_str())
            && !rest.is_empty()
        {
            value = rest.to_string();
            break;
        }
    }
    let normalizer = manifest
        .normalizers()
        .into_iter()
        .find(|(named, _)| *named == attribute);
    match normalizer {
        Some((_, name)) if !value.is_empty() => functions::normalizer(name).unwrap()(&value),
        _ => value,
    }
}

/// Attribute types the manifest names a pack function for.
fn attributes_with_functions(manifest: &Manifest) -> BTreeSet<&'static str> {
    let normalizers = manifest.normalizers().into_iter();
    let validators = manifest.validators().into_iter();
    normalizers
        .chain(validators)
        .map(|(attribute, _)| attribute)
        .collect()
}

/// Every `tests/<attribute>.csv` of a pack runs through the pack functions the
/// manifest names for that attribute type, the way the engine runs them.
#[test]
fn function_golden_tests() {
    let mut failures = Vec::new();
    let mut cases = 0;

    for root in pack_roots() {
        let pack = Pack::load(&root).unwrap_or_else(|err| panic!("{err}"));
        let manifest = &pack.manifest;
        for attribute in attributes_with_functions(manifest) {
            let file = root.join(format!("tests/{attribute}.csv"));
            assert!(file.is_file(), "{} is missing", file.display());
            let validator = manifest
                .validators()
                .into_iter()
                .find(|(named, _)| *named == attribute)
                .map(|(_, name)| functions::validator(name).unwrap());

            for (line, input, expected, warnings) in rows(&file) {
                cases += 1;
                let value = engine_value(manifest, attribute, &input);
                let validation = match &validator {
                    Some(validator) if !value.is_empty() => (validator.validate)(&value, None),
                    _ => Validation::default(),
                };
                if let (Some(kind), Some(validator)) = (validation.kind, &validator)
                    && !(validator.kinds)().contains(&kind)
                {
                    failures.push(format!(
                        "{}:{line}: `{input}` has kind `{kind}`, which {} does not declare",
                        file.display(),
                        validator.name
                    ));
                }
                let codes: Vec<String> = validation.warnings.into_iter().map(|w| w.code).collect();
                let expected_codes: Vec<&str> =
                    warnings.split(';').filter(|c| !c.is_empty()).collect();
                if value != expected || codes != expected_codes {
                    failures.push(format!(
                        "{}:{line}: `{input}` gave `{value}` {codes:?}, expected `{expected}` {expected_codes:?}",
                        file.display()
                    ));
                }
            }
        }
    }

    assert!(cases > 0, "no function test cases found");
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// A golden file that nothing runs would pass silently, so each one must be
/// named after a dictionary of its pack or an attribute type with functions.
#[test]
fn every_golden_file_is_run() {
    for root in pack_roots() {
        let pack = Pack::load(&root).unwrap_or_else(|err| panic!("{err}"));
        let attributes = attributes_with_functions(&pack.manifest);
        for file in test_files(&pack) {
            let name = file.file_stem().unwrap().to_string_lossy();
            assert!(
                pack.dictionary(&name).is_some() || attributes.contains(name.as_ref()),
                "{} tests no dictionary and no attribute type with functions",
                file.display()
            );
        }
    }
}

#[test]
fn dictionary_golden_tests() {
    let mut failures = Vec::new();
    let mut cases = 0;

    for root in pack_roots() {
        let pack = Pack::load(&root).unwrap_or_else(|err| panic!("{err}"));
        for file in test_files(&pack) {
            let name = file.file_stem().unwrap().to_string_lossy();
            let Some(dict) = pack.dictionary(&name) else {
                continue;
            };

            for (line, input, expected, warnings) in rows(&file) {
                cases += 1;

                let actual = dict.apply(&input);
                if actual != expected {
                    failures.push(format!(
                        "{}:{line}: `{input}` gave `{actual}`, expected `{expected}`",
                        file.display()
                    ));
                }
                // Dictionaries never produce warnings.
                if !warnings.is_empty() {
                    failures.push(format!(
                        "{}:{line}: dictionary tests cannot expect warnings",
                        file.display()
                    ));
                }
            }
        }
    }

    assert!(cases > 0, "no dictionary test cases found");
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
