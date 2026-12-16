# fita-pack-us

The United States pack for [Fita](https://github.com/Fita-data/fita): normalizes and validates US phone numbers (with the register of area codes), amounts and dates.

The crate embeds its `pack.yaml` as `fita_pack_us::BUNDLE`. Fita loads it through [`fita-pack`](https://crates.io/crates/fita-pack); there is no need to depend on this crate directly.

Sources and licenses of the reference data are in `data/SOURCES.md`.

License: Apache-2.0.
