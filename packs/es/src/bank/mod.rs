//! Bank accounts and the banks behind them: `es_iban` checks IBANs and
//! `es_bic` checks BICs (SWIFT codes), both against the register of Spanish
//! banks compiled into the pack.

pub mod bic;
pub mod iban;
mod register;

/// ISO 3166-1 code of Spain, as IBANs and BICs write it.
const COUNTRY: &str = "ES";
