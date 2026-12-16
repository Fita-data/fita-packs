# Roadmap

## 0.1
- [x] `fita-pack` crate that loads and checks `pack.yaml`, and bundles every pack
- [x] CI that runs every pack's golden tests
- [x] Spain: tax ids, company names, addresses, phones, IBAN and BIC with the bank register, amounts and dates
- [x] United States: company names, phones with area codes, amounts and dates

## Next
- [ ] Portugal, France and Germany packs, with contributors from those countries
- [ ] Generic issue detectors (shared bank accounts, invalid tax ids, missing required fields, stale records)

## Later
- [ ] Pack functions in WebAssembly, so a pack can ship without a fita release
- [ ] Pack publishing with version tags, outside crates.io
