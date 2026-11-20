//! Packs compiled into this crate, so Fita has them without any files. The
//! list comes from `build.rs`, which embeds every pack folder under `packs/`.

use std::io;
use std::path::Path;

use crate::{Pack, PackFiles, Result};

/// The files of one bundled pack, as they are in its folder under `packs/`.
pub struct Bundle {
    /// The pack name, which is also its folder.
    pub name: &'static str,
    /// `pack.yaml` and every CSV file of `dictionaries/`, as (path relative
    /// to the pack folder, content), such as `("pack.yaml", "pack: es...")`.
    pub files: &'static [(&'static str, &'static str)],
}

const BUNDLES: &[Bundle] = include!(concat!(env!("OUT_DIR"), "/bundles.rs"));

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
