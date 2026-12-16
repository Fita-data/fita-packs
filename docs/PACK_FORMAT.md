# Pack format

A pack is a folder under `packs/<country code>/`. It must be self contained and deterministic. The same input gives the same output on every machine and every run.

## pack.yaml

```yaml
pack: es
version: 0.1.0
country: ES
fita: ">=0.1, <0.3"          # compatible engine versions
countries: dictionaries/countries.csv   # optional: country names -> ISO codes
extends:
  tax_id:
    normalizer: es_tax_id     # optional, runs before the validator
    validator: es_tax_id      # declared in packs/es/src/lib.rs
    strip_prefix: [ES]
  company_name:
    legal_forms: dictionaries/legal_forms.csv
    stopwords: dictionaries/stopwords.csv
    abbreviations: dictionaries/abbreviations.csv
    leading_legal_forms: [FUNDACION, ASOCIACION, SAT, UTE, AIE]
    ampersand: Y
  person_name:
    compound_given_names: dictionaries/compound_given_names.csv
    particles: [DE, DEL, LA, LAS, LOS, Y, I]
  address:
    street_types: dictionaries/street_types.csv
    postcode: { pattern: "^[0-9]{5}$", province_from_prefix: dictionaries/provinces.csv }
    rest_markers: dictionaries/rest_markers.csv
    number_markers: [N, NO, NUM, NUMERO, NRO]
    street_prefixes: [DE LA, DE LAS, DE LOS, "DE L'", DEL, DELS, DE, DES, DA, DAS, DO, DOS, "D'", "L'"]
  phone:
    normalizer: es_phone      # optional, like every phone function
    validator: es_phone
    claim: es_phone           # optional: which values say they are Spanish
    default_region: ES
  iban:
    normalizer: es_iban
    validator: es_iban
  bic:                        # BIC, also called SWIFT code
    validator: es_bic
  amount:
    normalizer: es_amount
    validator: es_amount
  date:
    normalizer: es_date
    validator: es_date
    claim: es_date
```

## Dictionaries

Plain CSV, UTF-8, comma separated, with a header row. One mapping per row, variant first and canonical value second. Keep them sorted so diffs stay readable.

```csv
variant,canonical
C/,CALLE
CARRER,CALLE
AVDA.,AVENIDA
AVINGUDA,AVENIDA
```

`countries` maps country names, as people write them in the pack's languages, to ISO 3166-1 alpha-2 codes (`ESPAÑA,ES`). Fita uses it to read the country of a record and pick the pack of that country. ISO alpha-2 and alpha-3 codes (`ES`, `ESP`) are understood without it. Every canonical value must be an assigned code, or the pack does not load.

`company_name` gives Fita what it needs for the derived attributes `.core` and `.legal_form` of a company name. `legal_forms` maps every way of writing a legal form (`SOCIEDAD LIMITADA`, `S L`, `SRL`) to one canonical form (`SL`); Fita reads the variants as it reads names, so `S.L.` and `SL` are the same variant. Fita looks for the form at the end of a name, longest variant first, and also at the start for the canonical forms in `leading_legal_forms`, each of which must be a canonical value of `legal_forms`. `abbreviations` expands words of the core (`HNOS` to `HERMANOS`) and `stopwords`, with an empty canonical value, removes words from it. `ampersand` is the word `&` stands for. The data of one pack never applies to the records of another country.

`person_name` gives Fita the given names of several words (`compound_given_names`, a dictionary with empty canonical values, such as `MARIA JOSE`) and the `particles` left out of initials (`DE`, `Y`), for the derived attributes `.given`, `.family` and `.initials`. Without it the given name is the first word.

The domains of free email providers, for `email.is_free`, are shared by every pack: `crates/fita-pack/data/free_email_domains.txt`, one per line, read with `fita_pack::free_email_domains()`.

`address` gives Fita what it needs to split an address into the derived attributes `.street_type`, `.street`, `.number`, `.rest`, `.postcode`, `.city` and `.province`. `street_types` maps every way of writing a street type to one name, read like the address itself (uppercase, without accents or dots, so `Avda.` is `AVDA`); a variant may have two words (`POL IND`). `postcode.pattern` must be a fixed number of digits, `^[0-9]{5}$`; with `province_from_prefix` only postcodes whose first two digits are in that dictionary count, and they give the province. A postcode with one digit less followed by a city is read with its leading zero, as spreadsheets drop it. `rest_markers` (empty canonical values) are the words that start the floor, door or block, such as `PISO` or `NAVE`; a number right after one is not the street number. `number_markers` are written before the number (`Nº 12`) and dropped. `street_prefixes` are dropped from the start of the street name (`de la`); one ending in `'` is also dropped when it is joined to the name (`d'Aragó`).

Record where each dictionary comes from in `dictionaries/SOURCES.md`. Only use public data with a license that allows redistribution.

## Functions

Generic cleaning (uppercase, separators, whitespace) lives in the engine. Everything specific to a country lives in the pack. A pack only adds functions when a dictionary is not enough. Pack functions are written in Rust in `packs/<pack>/src/`, a crate that depends only on `fita-pack-api`. For now they are linked into Fita through `fita-pack`; later they run in wasmtime with no network, no file system and limits on memory and time.

The interface is in `fita-pack-api`. The engine runs, in order: its generic normalization, the manifest's `strip_prefix`, the pack's normalizer and the pack's validator. Empty values skip the pack functions. A normalizer returns the canonical form of the value, for example restoring the leading zeros of an old id, so equal ids match. A validator returns a list of warnings. For `tax_id` the value is uppercase ASCII letters and digits only. For `phone` it is ASCII digits, with a leading `+` when the number was written with one; anything country specific, such as the international prefix (`00` in Spain) or the national length, is for the pack. For `iban` it is the ISO 13616 electronic format, uppercase letters and digits without a leading `IBAN`. For `bic` it is uppercase letters and digits, with `XXX` added to a BIC of 8 characters, so both forms of the same bank are equal. For `amount` and `date` it is the value trimmed, with whitespace collapsed to single spaces. It never changes the value, never repeats it in a message and keeps no global state. Use the shared codes in `fita_pack_api::codes` when they fit.

Each pack crate declares its own functions in a `FUNCTIONS` constant (`fita_pack_api::PackFunctions`), with names that start with the pack name, such as `es_tax_id`. A validator takes the value and, optionally, the kinds the caller accepts, and returns a `Validation`: the kind it recognised, such as `cif`, or none when the format is unknown, and its warnings.

Validators that know several kinds of value are built as a strategy per kind, stacked in a `KindStack` (`fita_pack_api`). Each `KindStrategy` recognises its own shape and checks values of that shape; shapes never overlap. Without kinds, the strategy that recognises the value checks it. With kinds, only those strategies may: a value of another kind gets `unexpected_kind` and is not checked further, and a value no strategy recognises gets `unknown_format`. The validator declares every kind in its `ValidatorFn` (`kinds`, from the stack), so projects can require some of them per attribute (`kinds: [cif]`) and typos fail when the project loads. Kinds are lowercase, and a test fails if a golden row reports one the validator does not declare.

Every pack is a crate, even one with only data, because its crate is what carries its files (see [Bundled packs](#bundled-packs)). A new pack is wired in outside its folder, because Rust links code at build time: the crate in the workspace `members` and in the dependencies of `crates/fita-pack`, its `BUNDLE` in the `BUNDLES` list of `crates/fita-pack/src/bundled.rs`, and its `FUNCTIONS` in the `PACKS` list of `crates/fita-pack/src/functions.rs`. A test fails if a pack crate is missing there, if two packs declare the same name, or if a name does not start with its pack. A pack with no functions leaves its `FUNCTIONS` lists empty.

International standards every country shares live in `fita-pack-api`, so packs do not repeat them: `iban` (ISO 13616 shape and MOD 97-10 check digits), `bic` (ISO 9362 shape), `country` (assigned ISO 3166-1 codes), `currency` (ISO 4217 codes and their minor units), `money` (the money pattern, below) and `date` (the date pattern, below). A pack adds only what is its own, such as the length of its IBANs or the check digits inside its account numbers.

## Claims

A project can list several packs for one attribute type; the first one is the home pack of the values that do not say their country (see `ARCHITECTURE.md` in Fita). A pack that should take the values of its country in a project where it is not first names a claim for the type (`claim:` in `pack.yaml`), a `ClaimFn` in its `FUNCTIONS`. A claim gets the value after the generic normalization and the home pack's normalizer and answers whether the value says it is of the pack's country: a phone with its country code, an IBAN or BIC with its country, an amount with its currency. It must not claim values that say nothing, such as a phone without a country code, and it never judges whether the value is valid; the validator does. Claims of several countries may take the same value only if those packs read it the same way, such as `12 Mar 2024`, whose `Mar` is March in Spanish and in English. Otherwise the pack a value reaches would depend on the order of `packs:`. A test runs every golden value of every pack through every claim and fails on such a conflict. That is why the US pack claims `+1` only with a US area code: Canada shares `+1`.

## Money

Amounts are read with the money pattern in `fita_pack_api::money`, the same for every pack, and written in one canonical form: the integer digits, a `.` and the decimals of the currency, a space and the ISO 4217 code, such as `1234.50 EUR`, `-5.00 USD` or `1000 JPY`. Signs before or after the amount and accounting parentheses are read; separators are read by rule, not by country: the last of `.` and `,` is the decimal one when both appear, a repeated one groups thousands, and a single one followed by exactly 3 digits groups thousands only when the currency has fewer than 3 decimals. ISO 4217 codes are understood by every pack.

What a pack adds is a `Reading`: its home currency, for amounts written without one, and the symbols and words its country uses, because they are local (`$` is the dollar in the United States and the peso in Mexico). A new country needs only that and two small functions:

```rust
pub const READING: Reading = Reading {
    home: Currency::new("USD", 2),
    markers: &[("$", Currency::new("USD", 2)), ("US$", Currency::new("USD", 2))],
};

pub fn normalize(value: &str) -> String {
    READING.read(value).map_or_else(|_| value.to_string(), |amount| amount.canonical())
}
```

and a validator that returns `READING.check(&amount)` (`foreign_currency` with the country that issues the currency, `invalid_decimals`) plus anything of its own. Amounts in another currency are never converted; they keep their currency and only warn.

## Dates

Dates are read with the date pattern in `fita_pack_api::date`, the same for every pack, and written in ISO 8601, `2024-03-12`. Every pack reads ISO 8601 dates, also with a time, compact ones (`20240312`) and numbers that start with a 4 digit year. A time after a date is left out, without converting time zones. A two digit year below 70 is in the 2000s, and in the 1900s otherwise.

What a pack adds is a `date::Reading`: the order of its numeric dates (`DayMonthYear`, `MonthDayYear` or `YearMonthDay`), the names and abbreviations of the months in its languages, and the words to skip, such as `de` or weekday names. With a month name the order does not matter: the 4 digit number is the year and the other the day. The reading also gives the functions, so a pack's are one line each:

```rust
pub const READING: Reading = Reading {
    order: Order::DayMonthYear,
    months: &[("janvier", 1), ("janv", 1), /* ... */],
    skip: &["lundi", /* ... */],
};
pub fn normalize(value: &str) -> String { READING.normalize(value) }
pub fn validate(value: &str, _kinds: Option<&[&str]>) -> Validation { READING.validate(value) }
pub fn claims(value: &str) -> bool { READING.claims(value) }
```

A date claims a value that names one of its months, or numbers that only make a date in its order, such as `25/03/2024` for day first. `12/03/2024` reads as a date in both orders and says nothing, so it goes to the home pack: the first listed pack, or the pack of its source. Warnings: `invalid_date` for a day that does not exist, such as `31/02/2024`, and `unknown_format`.

## Reference data

Data that functions need, such as a register of banks, goes in `packs/<pack>/data/` with its source and license in `data/SOURCES.md`. The pack crate compiles it in with its own `build.rs`, because functions have no file system. The engine never loads these files and they are not bundled as dictionaries.

Bank registers are refreshed with `scripts/update_banks.py`, never by hand. It updates every pack with a `data/banks.csv` from the registry of its `country`, so a new country opts in by adding that file with the header `bank_code,bic,name` and running the script. The release used is written to `data/banks.version`.

A value of another country gets `foreign_country` with the country set on the warning (`Warning::in_country`), when the pack can tell it, as for IBANs and BICs. Fita counts those values per country and attribute in `foreign_countries` of `fita run`, which shows the packs a project is missing.

## Bundled packs

Each pack crate embeds its own `pack.yaml` and the CSV files of its `dictionaries/` at build time, in its `build.rs` (`write_bundle`), as `fita_pack_<name>::BUNDLE`, so they travel in its published package and Fita can use the pack without files. `crates/fita-pack/src/bundled.rs` gathers every bundle in `BUNDLES`, and a test checks that it holds exactly the packs under `packs/`, with the same content as the folders on disk. A manifest must keep the files it references in `dictionaries/`. `fita init` writes a bundled pack into a new project from the same bundle (`fita_pack::bundles`), and a project lists it as `<name>@<major>.<minor>`, such as `es@0.1`. Raise the version of a pack whenever its functions change behaviour, as the version is how a project notices.

## Tests

Every pack has `tests/<type>.csv` with three columns: input, expected normalized value and expected warning codes separated by `;` (empty if none). A file tests the dictionary with the same file stem, or the functions the pack names for that attribute type (`tax_id.csv`, `phone.csv`), run the way the engine runs it. Every attribute type with functions needs its file, and a file that tests nothing fails, so no golden file is skipped silently. CI fails if any row does not match. Fita runs the same files through its own pipeline, so both sides must agree.

Write cases for the tricky inputs, not only the happy path. Lowercase, accents, extra spaces, missing parts, regional language variants, prefixes, wrong check digits.

Rust tests live in the `tests/` folder of each crate (`crates/*/tests/`, `packs/<pack>/tests/`) and use only the public API. Source files hold no tests.

All test values are invented. Tax ids in tests must be valid by algorithm but must not belong to a real company or person. Avoid numbers that repeat or count (`12345678`, `0000000`) outside placeholder tests, because they raise `placeholder`.

## Spain pack reference

- **NIF.** 8 digits and a letter. The letter is `TRWAGMYFPDXBNJZSQVHLCKE[number % 23]`, so `11111111H` is valid and `11111111A` is not. No format puts digits first and a free letter last. A DNI that lost its leading zeros (`1234567L`) is padded to 8 digits by the normalizer.
- **NIE.** Starts with X, Y or Z. Replace with 0, 1 or 2 and apply the NIF rule. Old NIEs with 8 digits and a leading zero (`X01234567L`) lose that zero in the normalizer.
- **CIF.** Entity letter, 7 digits and a control character. Sum the digits in even positions, add the digit sum of double each odd position digit, take `(10 - total % 10) % 10`. Types `A`, `B`, `E` and `H` use that digit, types `N`, `P`, `Q`, `R`, `S` and `W` the letter `JABCDEFGHI[digit]`, and the rest either.
- **K, L and M.** The letter of the 7 digits with the NIF rule. Ids issued before 2008, when these letters were company types, used the CIF control letter, so that one is accepted too.
- **Warnings of `es_tax_id`.** `invalid_check_digit` when the shape is right but the control does not match, `missing_check_digit` for up to 8 digits with no letter (old DNIs stored without it), `unknown_format` when the value is not shaped like any Spanish tax id (for example a foreign VAT number).
- **Placeholders.** `placeholder` when the number inside the id (8 digits of a DNI, 7 of the rest, or a bare number of at least 7 digits) repeats one digit, counts up or counts down: `00000000T`, `11111111H`, `12345678Z`, `87654321X`, `X0000000T`, `B12345674`. It comes on its own when the id is otherwise valid, and after the check digit warning when it is not (`11111111A` gives `invalid_check_digit` then `placeholder`). The value is kept, so it still matches other records with the same placeholder until matching rules exclude it.
- **Kinds of `es_tax_id`.** One strategy each in `packs/es/src/tax_id/kinds/`: `dni` (digits first, also with no letter), `nie` (X, Y, Z), `klm` (K, L, M) and `cif` (every company letter). The kind comes from the shape, so an id with a wrong check digit still has one; an unknown format has none. Asked for `cif` only, a valid NIF gets `unexpected_kind`.
- **Not checked.** The rule that CIFs of non resident entities (province `00`) take a letter: many fictitious and real datasets break it, and types `A` and `B` always take a digit.
- **Amounts.** `es_amount` reads amounts in euros unless they say otherwise. `€`, `euro` and `euros` are the only symbol and words it knows, as no other currency symbol is used in Spain; other currencies are read by their ISO 4217 code, such as `USD 1,234.56`, and get `foreign_currency` with the country that issues them. The euro has 2 decimals, so `1,234 €` is 1234 euros and `0,125 €` gets `invalid_decimals`. Other symbols (`$`, `£`) and the peseta give `unknown_currency`, and anything else that is not an amount `unknown_format`. The code is in `packs/es/src/money/`.
- **Dates.** `es_date` reads day, month and year (`12/03/2024`, `12-03-24`) and Spanish month names and abbreviations (`12 de marzo de 2024`, `lunes, 12 de marzo de 2024`, `1º de abril`, `12-mar-24`). It claims Spanish month names and numeric dates that only read day first. Catalan, Galician and Basque month names are not read yet.
- **Banks.** `es_iban` and `es_bic` live together in `packs/es/src/bank/`, next to the register of Spanish banks both check against.
- **IBANs.** `es_iban` turns a Spanish account number of 20 digits (CCC), as old systems store it, into an IBAN. A Spanish IBAN has 24 characters: `ES`, the IBAN check digits, and the CCC, which is the bank code (4 digits), the office (4), 2 control digits and the account number (10). Each control digit is 11 minus the sum of 10 digits weighted `1, 2, 4, 8, 5, 10, 9, 7, 3, 6` modulo 11, where 11 gives 0 and 10 gives 1; the first covers `00`, bank and office, the second the account number.
- **Warnings of `es_iban`.** `invalid_check_digit` when the IBAN check digits or the CCC control digits do not match. `invalid_length` for a Spanish IBAN without 24 characters. `unknown_format` when the value is not an IBAN or a Spanish one has letters after `ES`. `unknown_bank` when the bank code is not in `data/banks.csv`. `foreign_country` for an IBAN of another country, plus `invalid_check_digit` if its IBAN check digits, which every country shares, do not match; the pack does not judge other countries' formats.
- **BICs.** `es_bic` checks BICs (SWIFT codes) as the engine passes them, always with a branch. `foreign_country` for a BIC of another country, `unknown_bank` when the institution (the first 8 characters) is not in `data/banks.csv`, `unknown_format` when the value is not a BIC. Branches are not checked.
- **Company names.** `legal_forms.csv` maps the legal forms of Spanish company, cooperative and association law, in Spanish, Catalan and Basque, to `SL`, `SLU`, `SLL`, `SLNE`, `SA`, `SAU`, `SAL`, `SCOOP` (every cooperative, `SCCL` included), `SC`, `CB`, `SAT`, `AIE`, `UTE`, `FUNDACION`, `ASOCIACION` and `SLP`. Foundations, associations, `SAT`, `UTE` and `AIE` are also found at the start of a name (`S.A.T. Valle Verde`). `CIA`, `COMPANIA`, `HERMANOS` and `HNOS` are stopwords, so `Hnos. García SLU` has core `GARCIA`.
- **Addresses.** Street types in Spanish, Catalan, Galician and Basque, with their usual abbreviations. Five digit postcodes from `01` to `52`; the province comes from the first two digits, with the official name, bilingual where it is (`ALACANT/ALICANTE`, `ARABA/ALAVA`), folded to uppercase without accents. Basque puts the street type after the name (`Nagusia kalea`), which is not recognised yet: only a type at the start counts.
- **Phones.** `es_phone` writes every number in E.164. A number without a country code is Spanish and gets `+34`; `0034` and `34` followed by 9 digits are read as the country code, as no Spanish number starts with 3; `00` followed by another country code becomes `+`. The ranges follow the Spanish numbering plan as published in Google's libphonenumber metadata (version 9.0.43); update them from there when the plan changes.
- **Kinds of `es_phone`.** One strategy each in `packs/es/src/phone/kinds/`: `mobile` (`6`, `71` to `74`, `78` and the mobile blocks inside `969` and `973`), `landline` (`400` and the geographic `8` and `9` ranges) and `non_geographic` (free `800` and `900`, premium `803`, `806` and `807`, shared cost `901` and `902`, personal `70` and corporate `51`). Machine to machine numbers (`590`) are not recognised. A domain that only wants mobiles uses `kinds: [mobile]`.
- **Warnings of `es_phone`.** `foreign_country` for a number with any country code other than `+34`, with no kind; the pack does not judge other countries' numbers. `invalid_length` when the first digits are a Spanish range but the number does not have 9 digits. `unknown_format` when no Spanish range starts that way.

## United States pack reference

- **Phones.** `us_phone` writes numbers in E.164: 10 digits get `+1`, `1` before 10 digits is read as the country code and `011`, the international prefix, becomes `+`. A US number is `+1`, a 3 digit area code, a 3 digit exchange that does not start with 0 or 1, and 4 digits. Area codes come from `data/area_codes.csv` (libphonenumber metadata, see `data/SOURCES.md`), which also knows the area codes of the other countries of `+1`, such as Canada, so those get `foreign_country` with their country.
- **Kinds of `us_phone`.** `geographic` (the United States does not tell fixed and mobile apart), `personal` (5XX), `toll_free` (800, 833, 844, 855, 866, 877, 888) and `premium` (900). An area code has one kind.
- **Warnings of `us_phone`.** `foreign_country` for another country code or the area code of another country, `invalid_length` without 10 digits, `unknown_format` for an area code or exchange not in use.
- **Claims.** Phones with `+1` and a US area code; amounts with `$`, `US$` or `USD`.
- **Dates.** `us_date` reads month, day and year (`03/12/2024`) and English month names (`March 12th, 2024`, `Tuesday, March 12, 2024`, `Sept. 5, 2024`). It claims English month names and numeric dates that only read month first.
- **Amounts.** `us_amount` reads amounts in dollars unless they say otherwise, with `$` and `US$`; other currencies by their ISO 4217 code.
