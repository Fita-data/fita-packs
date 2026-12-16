# Changelog

All notable changes to the crates of this repository are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the crates follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - Unreleased

First release on crates.io: `fita-pack-api`, `fita-pack-es`, `fita-pack-us` and `fita-pack`.

### Added

- `fita-pack` loads and validates `pack.yaml`, loads CSV dictionaries and runs the functions of every bundled pack.
- Every pack crate embeds its manifest and dictionaries (`BUNDLE`), so Fita needs no pack files on disk.
- Spain pack (`es@0.1`): NIF, NIE, CIF and KLM tax ids with check digits and placeholder detection; phones in E.164 with landline, mobile and non-geographic kinds; IBAN with the register of Spanish bank codes; BIC; amounts and dates in Spanish formats; dictionaries of legal forms, stopwords, street types and provinces.
- United States pack (`us@0.1`): phones with the register of area codes, amounts and dates.
- Shared helpers in `fita-pack-api` for IBAN, BIC, amounts, dates, currencies and countries (ISO 3166-1 alpha-2 and alpha-3), and the warning codes every pack uses.
- `countries:` in `pack.yaml`: a dictionary of country names in the pack's languages, which Fita reads to pick the pack of each record from its country. The `es` pack names countries in Spanish (and Spain in Catalan and Basque), the `us` pack in English.
- `company_name` in `pack.yaml` gains `abbreviations`, `leading_legal_forms` and `ampersand`, for the core and the legal form of company names. The `es` pack's legal forms follow Spanish company law with one code per form (every cooperative is `SCOOP`); the `us` pack adds US legal forms, stopwords and abbreviations.
- `address` in `pack.yaml` gains `rest_markers`, `number_markers` and `street_prefixes`, and `postcode.pattern` must be a fixed number of digits. The `es` pack lists street types in four languages, rest markers and the official province names, bilingual where they are.
- `person_name` in `pack.yaml`, with `compound_given_names` and `particles`; the `es` pack lists Spanish compound given names. `fita_pack::free_email_domains()` gives the shared list of free email providers.
