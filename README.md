# fita-packs

Country packs and issue detectors for [Fita](https://github.com/Fita-data/fita).

A pack teaches Fita how identifiers, company names, addresses and phones look in one country. It normalizes values, validates them and adds the derived attributes the matching rules use. Packs live outside the engine so a new country can ship without a new Fita release.

## Layout

```
packs/
  es/                 Spain (first pack)
    pack.yaml         manifest
    dictionaries/     CSV reference tables
    Cargo.toml, src/  optional functions, a Rust crate (native now, WebAssembly later)
    data/             reference data the functions compile in, such as a bank register
    tests/            golden input and expected output
  us/                 United States: phones and amounts
  pt/ fr/ de/         planned
detectors/            issue detectors that are not country specific
crates/
  fita-pack           loader and validator for pack.yaml, the functions of every
                      pack and every pack bundled, shared by Fita and CI
  fita-pack-api       interface between Fita and pack functions
scripts/
  update_banks.py     refreshes the bank registers in packs/*/data/ from their source
docs/
  PACK_FORMAT.md      how a pack is built
  ROADMAP.md          planned work
```

## Using a pack

In a Fita project:

```yaml
# fita.yaml
packs:
  - es@0.1
```

Fita reads each pack from `<project>/packs/<name>/`. `fita init` writes the list and copies the packs bundled in `fita-pack` there (`fita init my-project --pack es`). A project without a `packs` key gets a warning while one pack is bundled, and an error once several are, so every project says which countries it uses.

## Writing a pack

Read [docs/PACK_FORMAT.md](docs/PACK_FORMAT.md). Every function needs golden tests, and CI runs them before a pack is published.

## License

Apache License 2.0. Dictionaries built from public sources keep a note of their source and license in `dictionaries/SOURCES.md`.
