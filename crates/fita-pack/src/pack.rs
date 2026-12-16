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

        if let Some(relative) = &manifest.countries {
            let countries = dictionaries.get(relative.as_path());
            let wrong = countries
                .into_iter()
                .flat_map(Dictionary::entries)
                .find(|(_, code)| !fita_pack_api::country::is_assigned(code));
            if let Some((variant, code)) = wrong {
                return Err(Error::invalid(
                    root.join(relative),
                    format!(
                        "`{variant}` maps to `{code}`, which is not an ISO 3166-1 alpha-2 code"
                    ),
                ));
            }
        }

        if let Some(company) = &manifest.extends.company_name {
            let forms = company
                .legal_forms
                .as_deref()
                .and_then(|relative| dictionaries.get(relative));
            let unknown = company.leading_legal_forms.iter().find(|form| {
                !forms.is_some_and(|forms| forms.entries().any(|(_, canonical)| canonical == *form))
            });
            if let Some(form) = unknown {
                return Err(Error::invalid(
                    &manifest_path,
                    format!(
                        "leading_legal_forms: `{form}` is not a canonical value of legal_forms"
                    ),
                ));
            }
        }

        Ok(Pack {
            root: root.to_path_buf(),
            manifest,
            dictionaries,
        })
    }

    /// The dictionary at `relative`, a path the manifest names.
    pub fn dictionary_at(&self, relative: Option<&Path>) -> Option<&Dictionary> {
        self.dictionaries.get(relative?)
    }

    /// The country names of the pack, if its manifest lists them.
    pub fn countries(&self) -> Option<&Dictionary> {
        let relative = self.manifest.countries.as_deref()?;
        self.dictionaries.get(relative)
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
