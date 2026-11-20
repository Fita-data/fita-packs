//! Embeds every pack under `packs/`, so `bundled()` needs no list to keep in
//! sync: for each folder with a `pack.yaml`, that file and every CSV file in
//! its `dictionaries/` folder.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const MANIFEST_FILE: &str = "pack.yaml";
const DICTIONARIES_DIR: &str = "dictionaries";

fn main() {
    let crate_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let packs = crate_dir
        .join("../../packs")
        .canonicalize()
        .expect("the packs folder exists");
    println!("cargo::rerun-if-changed={}", packs.display());

    let mut code = String::from("&[\n");
    for root in sorted_entries(&packs) {
        if !root.join(MANIFEST_FILE).is_file() {
            continue;
        }
        let name = file_name(&root);
        writeln!(
            code,
            "    Bundle {{\n        name: {name:?},\n        files: &["
        )
        .unwrap();
        for relative in pack_files(&root) {
            let absolute = root.join(&relative);
            let absolute = absolute.to_str().expect("pack paths are UTF-8");
            writeln!(
                code,
                "            ({relative:?}, include_str!({absolute:?})),"
            )
            .unwrap();
        }
        code.push_str("        ],\n    },\n");
    }
    code.push_str("]\n");

    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo"));
    fs::write(out.join("bundles.rs"), code).expect("OUT_DIR is writable");
}

/// `pack.yaml` and `dictionaries/*.csv`, as paths relative to the pack root.
fn pack_files(root: &Path) -> Vec<String> {
    let mut files = vec![MANIFEST_FILE.to_string()];
    let dictionaries = root.join(DICTIONARIES_DIR);
    if dictionaries.is_dir() {
        for path in sorted_entries(&dictionaries) {
            if path.extension().is_some_and(|ext| ext == "csv") {
                files.push(format!("{DICTIONARIES_DIR}/{}", file_name(&path)));
            }
        }
    }
    files
}

fn sorted_entries(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.expect("readable folder entry").path())
        .collect();
    entries.sort();
    entries
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .expect("pack file names are UTF-8")
        .to_string()
}
