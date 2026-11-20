use super::{COUNTRY_CODE, NATIONAL_LENGTH};

/// What is dialled in the United States before a country code.
const INTERNATIONAL_PREFIX: &str = "011";

/// Writes a phone number in E.164, reading it as a US number unless it says
/// otherwise:
///
/// - a number with a country code is kept, `+34...` stays as it is;
/// - the international prefix becomes `+`, `01134600000001` is `+34600000001`;
/// - the trunk prefix `1` before 10 digits is the country code, so
///   `12125550123` is `+12125550123`;
/// - any other number is national and gets `+1`, `2125550123` is
///   `+12125550123`.
///
/// Values that are not digits with an optional leading `+` are returned
/// unchanged, for the validator to judge.
pub fn normalize(value: &str) -> String {
    let digits = value.strip_prefix('+').unwrap_or(value);
    let is_number = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    if !is_number || value.starts_with('+') {
        return value.to_string();
    }
    if let Some(rest) = value.strip_prefix(INTERNATIONAL_PREFIX)
        && !rest.is_empty()
    {
        return format!("+{rest}");
    }
    let country_digits = &COUNTRY_CODE[1..];
    if value.len() == country_digits.len() + NATIONAL_LENGTH && value.starts_with(country_digits) {
        return format!("+{value}");
    }
    format!("{COUNTRY_CODE}{value}")
}
