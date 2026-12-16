# fita-pack

Loads and validates [Fita](https://github.com/Fita-data/fita) country packs, and bundles every published pack so Fita works without any pack files on disk.

```rust
let packs = fita_pack::bundled()?;          // every bundled pack
let es = fita_pack::Pack::load("packs/es")?; // a pack folder
```

A pack is a folder with a `pack.yaml` manifest, CSV dictionaries and optional functions. The format is in [docs/PACK_FORMAT.md](https://github.com/Fita-data/fita-packs/blob/main/docs/PACK_FORMAT.md).

License: Apache-2.0.
