//! Loading a pack and checking it is consistent.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::files::{Folder, PackFiles};
use crate::{Dictionary, Error, Manifest, Result, rules};

pub const MANIFEST_FILE: &str = "pack.yaml";

/// A loaded and validated pack.
#[derive(Debug, Clone)]
pub struct Pack {
    pub root: PathBuf,
    pub manifest: Manifest,
    /// Dictionaries keyed by their path relative to the pack root, as written
    /// in the manifest.
    pub dictionaries: BTreeMap<PathBuf, Dictionary>,
}

impl Pack {
    /// Loads `<root>/pack.yaml` and every dictionary it references.
    ///
    /// Fails if the manifest does not parse, breaks a rule (name, country,
    /// functions, dictionary paths), or a dictionary is missing or malformed.
    pub fn load(root: impl AsRef<Path>) -> Result<Self> {
        Self::from_files(&Folder::new(root.as_ref()))
    }

    /// Loads a pack from any source of files, such as a folder or a bundle.
    pub fn from_files(files: &impl PackFiles) -> Result<Self> {
        let root = files.root();
        let manifest_path = root.join(MANIFEST_FILE);
        let text = read(files, Path::new(MANIFEST_FILE))?;
        let manifest: Manifest = serde_saphyr::from_str(&text).map_err(|source| Error::Yaml {
            path: manifest_path.clone(),
            source: Box::new(source),
        })?;

        let folder = root.file_name().and_then(|n| n.to_str()).unwrap_or("");
        rules::check(&manifest, folder, &manifest_path)?;

        let mut dictionaries = BTreeMap::new();
        for relative in manifest.dictionaries() {
            let text = read(files, relative)?;
            let dictionary = Dictionary::from_reader(text.as_bytes(), &root.join(relative))?;
            dictionaries.insert(relative.to_path_buf(), dictionary);
        }

        Ok(Pack {
            root: root.to_path_buf(),
            manifest,
            dictionaries,
        })
    }

    /// Finds a dictionary by file stem, for example `street_types`.
    pub fn dictionary(&self, name: &str) -> Option<&Dictionary> {
        self.dictionaries
            .iter()
            .find(|(path, _)| path.file_stem().is_some_and(|s| s == name))
            .map(|(_, dict)| dict)
    }
}

fn read(files: &impl PackFiles, relative: &Path) -> Result<String> {
    files.read(relative).map_err(|source| Error::Io {
        path: files.root().join(relative),
        source,
    })
}
