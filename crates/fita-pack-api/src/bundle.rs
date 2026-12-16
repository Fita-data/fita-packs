//! The files of a pack, compiled into its crate so Fita needs no pack folder.

/// The files of one pack, as they are in its folder under `packs/`.
#[derive(Debug, Clone, Copy)]
pub struct Bundle {
    /// The pack name, which is also its folder.
    pub name: &'static str,
    /// `pack.yaml` first, then every CSV file of `dictionaries/`, as (path
    /// relative to the pack folder, content), such as `("pack.yaml", "pack: es...")`.
    pub files: &'static [(&'static str, &'static str)],
}
