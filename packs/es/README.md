# fita-pack-es

The Spain pack for [Fita](https://github.com/Fita-data/fita): normalizes and validates NIF, NIE, CIF and KLM tax ids, Spanish phones, IBAN (with the register of bank codes), BIC, amounts and dates, and ships the dictionaries of legal forms, stopwords, street types and provinces.

The crate embeds its `pack.yaml` and dictionaries as `fita_pack_es::BUNDLE`. Fita loads it through [`fita-pack`](https://crates.io/crates/fita-pack); there is no need to depend on this crate directly.

Sources and licenses of the reference data are in `data/SOURCES.md` and `dictionaries/SOURCES.md`.

License: Apache-2.0.
