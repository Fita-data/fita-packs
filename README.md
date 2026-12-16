# fita-packs

[![CI](https://github.com/Fita-data/fita-packs/actions/workflows/ci.yml/badge.svg)](https://github.com/Fita-data/fita-packs/actions) [![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE) [![Docs](https://img.shields.io/badge/docs-fita-243554)](https://fita-data.github.io/fita-docs/)

Country packs for [fita](https://github.com/Fita-data/fita).

A tax id, a phone or a company name looks different in every country. A pack teaches fita how they look in one: how to normalize a value, how to check it, and which parts to derive from it. The engine knows no country; everything country specific lives here, so a country can be added without a new fita release.

## Packs

| Pack | Status | Tax ids | Company names | Addresses | Phones | Bank accounts | Amounts and dates |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `es` Spain | 0.1, bundled | NIF, NIE, CIF and KLM, check digit or letter, `ES` prefix, placeholders | legal forms, stopwords, abbreviations | street types in Spanish, Catalan, Galician and Basque; postcodes and provinces | numbering plan, mobile or landline | IBAN with the bank codes of the Banco de España register, BIC | `1.234,56`, `31/12/2026`, month names |
| `us` United States | 0.1, bundled | | legal forms, stopwords, abbreviations | | area codes, toll free and premium | | `1,234.56`, `12/31/2026`, month names |
| `pt` Portugal, `fr` France, `de` Germany | wanted | | | | | | |

IBAN and BIC shapes, ISO country and currency codes, and the reading of amounts and dates are shared by every pack, in `fita-pack-api`.

## Using a pack

`fita init my-project --pack es` writes the pack into the project, under `packs/es/`, and lists it in `fita.yaml`:

```yaml
packs:
  - es@0.1
```

A project can use several packs: the first one takes the values that do not say their country, and each source can name its own with `pack:`. The [country packs page](https://fita-data.github.io/fita-docs/en/concepts/country-packs/) of the documentation explains what a pack does in a run.

## Adding a country

This is the best place to start contributing to fita: you need to know a country's data, and a little Rust for its check digits. Open an issue first, saying which country and what you plan to cover, so nobody does the same work twice.

1. **Copy the smallest pack.** `packs/us` has only functions and dictionaries.

   ```sh
   cp -r packs/us packs/pt
   ```

   In `packs/pt/Cargo.toml`, name the crate `fita-pack-pt`. In `packs/pt/pack.yaml`, set `pack: pt`, `version: 0.1.0` and `country: PT`, and keep only the types you will cover.

2. **Write the dictionaries.** Legal forms (`variant,canonical`, such as `LDA,LDA` and `LIMITADA,LDA`), stopwords and abbreviations for company names, street types for addresses. Say where each list comes from, and its license, in `dictionaries/SOURCES.md`. Most of a pack's value is here, and it needs no code.

3. **Write the functions.** Only where a dictionary is not enough: a tax id with a check digit, a phone numbering plan. Each one is a plain Rust function in `packs/pt/src/`, declared in the `FUNCTIONS` constant of `src/lib.rs` with a name that starts with the pack, such as `pt_tax_id`, and named in `pack.yaml`. [docs/PACK_FORMAT.md](docs/PACK_FORMAT.md#functions) says what a normalizer, a validator and a claim receive and return. Amounts and dates are a `Reading` of a few lines each.

4. **Write the golden tests.** One `tests/<type>.csv` per type with functions, and per dictionary: input, expected value, expected warning codes. Put in the hard cases: lower case, accents, spaces, prefixes, wrong check digits, placeholders. Every value must be invented; a tax id must be valid by its algorithm and belong to nobody.

5. **Wire it in.** Add `packs/pt` to the workspace `members` in `Cargo.toml`, `fita-pack-pt` to the dependencies of `crates/fita-pack/Cargo.toml`, `fita_pack_pt::BUNDLE` to `BUNDLES` in `crates/fita-pack/src/bundled.rs` and `fita_pack_pt::FUNCTIONS` to `PACKS` in `crates/fita-pack/src/functions.rs`. Tests fail until all four are there.

6. **Check.**

   ```sh
   cargo fmt --all
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   cargo test --workspace --all-features
   ```

7. **Try it in fita.** With fita checked out next to this repository, point it at your local `fita-pack` in `fita/.cargo/config.toml`, as its [development guide](https://github.com/Fita-data/fita/blob/main/docs/DEVELOPMENT.md) explains:

   ```toml
   [patch.crates-io]
   fita-pack = { path = "../fita-packs/crates/fita-pack" }
   ```

   Then, from the fita folder, `cargo run -p fita -- init try-pt --pack pt --from sample.csv` makes a project with your pack, and `cargo run -p fita -- sources test sample --project try-pt` shows what it does with each value. Use a sample with invented values.

8. **Open a pull request** with a short note on the sources you used. Add the country to the table above.

## Layout

```
packs/
  es/                 Spain
  us/                 United States
    pack.yaml         manifest: which functions and dictionaries each type uses
    dictionaries/     CSV reference tables, with SOURCES.md
    src/              functions, in Rust
    data/             reference data the functions compile in, such as area codes
    tests/            golden CSV files and Rust tests
crates/
  fita-pack           loads and checks packs, and bundles every pack for fita
  fita-pack-api       what a pack's functions implement, and the standards every country shares
scripts/
  update_banks.py     refreshes the bank registers in packs/*/data/
docs/
  PACK_FORMAT.md      how a pack is built
  ROADMAP.md          planned work
```

## License

Apache License 2.0. Dictionaries and reference data built from public sources keep a note of their source and license in their `SOURCES.md`.
