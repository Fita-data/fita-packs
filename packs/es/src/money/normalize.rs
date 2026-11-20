use super::READING;

/// Writes an amount in the canonical form of the money pattern, such as
/// `1.234,5 €` as `1234.50 EUR` and `USD 1,234.56` as `1234.56 USD`. An amount
/// without a currency is in euros. Values that are not amounts are returned
/// unchanged, for the validator to judge.
pub fn normalize(value: &str) -> String {
    READING
        .read(value)
        .map_or_else(|_| value.to_string(), |amount| amount.canonical())
}
