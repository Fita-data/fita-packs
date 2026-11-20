/// Whether the number inside a normalized tax id is filler: at least 7 digits
/// that repeat (`00000000`), count up (`12345678`) or count down (`87654321`).
/// Values with no recognizable number part are never placeholders.
pub(super) fn is_placeholder(value: &str) -> bool {
    let bytes = value.as_bytes();
    let digits = match bytes {
        [first, middle @ .., _] if bytes.len() == 9 && !first.is_ascii_digit() => middle,
        [digits @ .., _] if bytes.len() == 9 => digits,
        _ if bytes.iter().all(u8::is_ascii_digit) => bytes,
        _ => return false,
    };
    if digits.len() < 7 || !digits.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let step = i16::from(digits[1]) - i16::from(digits[0]);
    (-1..=1).contains(&step)
        && digits
            .windows(2)
            .all(|pair| i16::from(pair[1]) - i16::from(pair[0]) == step)
}
