//! Where the files of a pack come from.

use std::io;
use std::path::{Path, PathBuf};

/// The files of one pack. Paths are relative to the pack root.
pub trait PackFiles {
    /// The pack root. Its last component must be the pack name.
    fn root(&self) -> &Path;

    /// Reads one file of the pack.
    fn read(&self, relative: &Path) -> io::Result<String>;
}

/// A pack folder on disk, such as `packs/es`.
pub struct Folder {
    root: PathBuf,
}

impl Folder {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl PackFiles for Folder {
    fn root(&self) -> &Path {
        &self.root
    }

    fn read(&self, relative: &Path) -> io::Result<String> {
        std::fs::read_to_string(self.root.join(relative))
    }
}
