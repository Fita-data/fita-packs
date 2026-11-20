# Data sources

Reference data the pack's functions compile in. Unlike `dictionaries/`, the engine never loads these files: `build.rs` turns them into tables inside the pack crate, so the functions need no files at run time.

| File | Content | Source | License |
|------|---------|--------|---------|
| `banks.csv` | Spanish bank codes (the 4 digits after the check digits of an IBAN), the BIC of each bank where it has one, and its name. One row per code and BIC, sorted. Codes of banks that merged or closed are kept, because their IBANs still appear in old records. | Registro de Entidades of the Banco de España, as compiled in `generated_es.json` and `manual_es.json` of the [schwifty](https://github.com/mdomke/schwifty) package. The release used is in `banks.version`. | schwifty is MIT. The underlying register is public administrative data of the Banco de España, reusable under Ley 37/2007 on the reuse of public sector information. **To confirm before publishing:** the reuse terms of the Banco de España for this register. |

## Known gaps

- The register lists entities, not whether they still operate. `unknown_bank` means a code is not in the file, not that an account is closed.
- Banks registered after the release in `banks.version` are missing until the file is refreshed. A missing bank gives a warning, never an error.
- About a third of the codes have no BIC in the source, so the BIC check knows fewer banks than the IBAN check.

## Refreshing `banks.csv`

Never edit it by hand. `scripts/update_banks.py` (Python 3.10 or newer, standard library only) downloads the latest schwifty release from PyPI, checks its SHA-256, rewrites `banks.csv` and `banks.version`, and lists the bank codes and BICs that come and go for the reviewer. `--check` changes nothing and exits with 1 when the file is out of date, so a scheduled job can run it. It refuses to drop more than 20% of the codes at once unless given `--allow-shrink`, as that is more likely a broken release than closed banks.

The build fails on any row that breaks the format: header `bank_code,bic,name`, one row per code and BIC, sorted by code and then BIC, a code of 4 digits and a BIC empty or of 8 or 11 characters.
