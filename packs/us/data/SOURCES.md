# Data sources

Reference data the pack's functions compile in. `build.rs` turns them into tables inside the pack crate, so the functions need no files at run time. The engine never loads these files.

| File | Content | Source | License |
|------|---------|--------|---------|
| `area_codes.csv` | Every area code of the North American Numbering Plan (`+1`) in use: for the United States, the kind of its numbers (`geographic`, `personal`, `toll_free`, `premium`); for the other countries that share `+1`, their ISO 3166-1 code, such as `CA`. | Metadata of Google's libphonenumber, as published in the `phonenumbers` Python package, version 9.0.43: an area code belongs to the country whose numbers it validates, and its kind is the type libphonenumber gives them. | libphonenumber is Apache-2.0. |

## Known gaps

- The United States does not tell mobile and fixed numbers apart, so both are `geographic`.
- Territories with their own ISO 3166-1 code, such as Puerto Rico (`PR`) and Guam (`GU`), are other countries here, as everywhere else in Fita.
- Area code 983 is only in use for exchanges that do not start with 6, which the pack checks. Personal area codes 523 and 524 are only partly in use, and the pack accepts all of them.

## Refreshing `area_codes.csv`

Keep the header `area_code,country,kind`, one row per area code, sorted. An area code has 3 digits and does not start with 0 or 1; a row of `US` has a kind, any other country has none. The build fails on any row that breaks these rules.
