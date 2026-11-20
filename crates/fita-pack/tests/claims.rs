//! Claims of different packs may take the same value only if those packs
//! read it the same way, or the pack a value reaches would depend on the
//! order of `packs:` in a project. Checked on every golden value of every
//! pack, before and after its own normalizer.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fita_pack::{Pack, functions};

fn packs() -> Vec<Pack> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut roots: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join(fita_pack::MANIFEST_FILE).is_file())
        .collect();
    roots.sort();
    roots.iter().map(|root| Pack::load(root).unwrap()).collect()
}

/// Golden values of `attribute` in every pack: inputs and expected values.
fn golden_values(packs: &[Pack], attribute: &str) -> BTreeSet<String> {
    let mut values = BTreeSet::new();
    for pack in packs {
        let file = pack.root.join(format!("tests/{attribute}.csv"));
        let Ok(mut reader) = csv::Reader::from_path(&file) else {
            continue;
        };
        for record in reader.records() {
            let record = record.unwrap();
            // What a claim can see: the value as generic cleaning leaves
            // it, and normalized.
            let clean: String = record[0].split_whitespace().collect::<Vec<_>>().join(" ");
            values.insert(clean);
            values.insert(record[1].to_string());
        }
    }
    values
}

#[test]
fn packs_that_claim_the_same_value_read_it_the_same_way() {
    let packs = packs();
    let attributes: BTreeSet<&str> = packs
        .iter()
        .flat_map(|pack| {
            pack.manifest
                .claims()
                .into_iter()
                .map(|(attribute, _)| attribute)
        })
        .collect();
    let mut checked = 0;
    for attribute in attributes {
        let claimants: Vec<(&str, fita_pack::Claim, Option<&str>)> = packs
            .iter()
            .filter_map(|pack| {
                let manifest = &pack.manifest;
                let claim = manifest
                    .claims()
                    .into_iter()
                    .find(|(a, _)| *a == attribute)?
                    .1;
                let normalizer = manifest
                    .normalizers()
                    .into_iter()
                    .find(|(a, _)| *a == attribute)
                    .map(|(_, name)| name);
                Some((
                    manifest.pack.as_str(),
                    functions::claim(claim).unwrap(),
                    normalizer,
                ))
            })
            .collect();
        for value in golden_values(&packs, attribute) {
            let readings: BTreeSet<(String, &str)> = claimants
                .iter()
                .filter(|(_, claims, _)| claims(&value))
                .map(|(pack, _, normalizer)| {
                    let read = match normalizer {
                        Some(name) => functions::normalizer(name).unwrap()(&value),
                        None => value.clone(),
                    };
                    (read, *pack)
                })
                .collect();
            let distinct: BTreeSet<&String> = readings.iter().map(|(read, _)| read).collect();
            assert!(
                distinct.len() <= 1,
                "{attribute} `{value}` is claimed by several packs that read it differently: {readings:?}"
            );
            checked += 1;
        }
    }
    assert!(checked > 100, "only {checked} values checked");
}
