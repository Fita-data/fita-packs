/// Restores the canonical 9 character form of ids written in old formats:
///
/// - a DNI that lost its leading zeros, `1234567L` becomes `01234567L`;
/// - an old NIE with 8 digits, `X01234567L` becomes `X1234567L`.
///
/// Anything else is returned unchanged, for the validator to judge.
pub fn normalize(value: &str) -> String {
    let Some((&control, body)) = value.as_bytes().split_last() else {
        return String::new();
    };
    if !control.is_ascii_uppercase() {
        return value.to_string();
    }
    match body {
        [b'X' | b'Y' | b'Z', b'0', digits @ ..] if digits.len() == 7 && all_digits(digits) => {
            format!("{}{}", &value[..1], &value[2..])
        }
        digits if (1..8).contains(&digits.len()) && all_digits(digits) => format!("{value:0>9}"),
        _ => value.to_string(),
    }
}

fn all_digits(bytes: &[u8]) -> bool {
    bytes.iter().all(u8::is_ascii_digit)
}
