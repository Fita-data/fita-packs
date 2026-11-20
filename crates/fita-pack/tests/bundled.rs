//! The bundled packs must be exactly the packs under `packs/`.

use std::path::Path;

use fita_pack::{MANIFEST_FILE, Pack, bundled, bundles};

fn packs_on_disk() -> Vec<Pack> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut roots: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join(MANIFEST_FILE).is_file())
        .collect();
    roots.sort();
    roots.iter().map(|root| Pack::load(root).unwrap()).collect()
}

#[test]
fn every_pack_on_disk_is_bundled_with_the_same_content() {
    let bundled = bundled().unwrap();
    let on_disk = packs_on_disk();
    let names =
        |packs: &[Pack]| -> Vec<String> { packs.iter().map(|p| p.manifest.pack.clone()).collect() };
    assert_eq!(names(&bundled), names(&on_disk));
    for (bundled, on_disk) in bundled.iter().zip(&on_disk) {
        let name = &on_disk.manifest.pack;
        assert_eq!(bundled.manifest, on_disk.manifest, "manifest of {name}");
        assert_eq!(
            bundled.dictionaries, on_disk.dictionaries,
            "dictionaries of {name}"
        );
    }
}

#[test]
fn bundled_packs_have_the_pack_name_as_root() {
    for pack in bundled().unwrap() {
        assert_eq!(pack.root, Path::new(&pack.manifest.pack));
    }
}

#[test]
fn the_files_of_each_bundle_are_those_on_disk() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let names: Vec<&str> = bundles().iter().map(|bundle| bundle.name).collect();
    let loaded: Vec<String> = bundled()
        .unwrap()
        .into_iter()
        .map(|p| p.manifest.pack)
        .collect();
    assert_eq!(names, loaded);
    for bundle in bundles() {
        assert_eq!(bundle.files[0].0, MANIFEST_FILE, "{}", bundle.name);
        for (path, content) in bundle.files {
            let on_disk = std::fs::read_to_string(dir.join(bundle.name).join(path)).unwrap();
            assert_eq!(*content, on_disk, "{}/{path}", bundle.name);
        }
    }
}
