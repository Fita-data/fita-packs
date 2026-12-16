# fita-pack-api

The interface between [Fita](https://github.com/Fita-data/fita) and the functions of its country packs: normalizers, validators, claims, the shared warning codes and the `Bundle` type a pack uses to ship its manifest and dictionaries.

Shared helpers for IBAN, BIC, amounts, dates, currencies and countries live here too, so every pack checks them the same way.

You only need this crate to write a pack. To use packs, depend on [`fita-pack`](https://crates.io/crates/fita-pack). See [docs/PACK_FORMAT.md](https://github.com/Fita-data/fita-packs/blob/main/docs/PACK_FORMAT.md).

License: Apache-2.0.
