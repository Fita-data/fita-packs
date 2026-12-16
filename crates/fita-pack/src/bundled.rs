//! Packs compiled into this crate, so Fita has them without any files. Each
//! pack crate embeds its own `pack.yaml` and dictionaries; this list gathers
//! them, and a test checks it holds every pack under `packs/`.

use std::io;
use std::path::Path;

use crate::{Pack, PackFiles, Result};

pub use fita_pack_api::Bundle;

/// Every bundled pack, sorted by name.
const BUNDLES: &[Bundle] = &[fita_pack_es::BUNDLE, fita_pack_us::BUNDLE];

/// Loads every bundled pack. Their `root` is the pack name, as there is no folder.
pub fn bundled() -> Result<Vec<Pack>> {
    BUNDLES.iter().map(Pack::from_files).collect()
}

/// The files of every bundled pack, sorted by name, to write a pack into a
/// project.
pub fn bundles() -> &'static [Bundle] {
    BUNDLES
}

impl PackFiles for Bundle {
    fn root(&self) -> &Path {
        Path::new(self.name)
    }

    fn read(&self, relative: &Path) -> io::Result<String> {
        self.files
            .iter()
            .find(|(file, _)| Path::new(file) == relative)
            .map(|(_, text)| text.to_string())
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "not bundled"))
    }
}
