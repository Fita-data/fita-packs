//! The control digits inside a Spanish account number (CCC).

/// Weights of the 10 digits each control digit is computed from.
const WEIGHTS: [u32; 10] = [1, 2, 4, 8, 5, 10, 9, 7, 3, 6];

/// Whether the 2 control digits of a 20 digit account match the rest: the
/// first one covers bank and office, the second the account number.
pub(super) fn has_valid_control_digits(account: &[u8]) -> bool {
    let [bank_and_office @ .., first, second] = &account[..10] else {
        return false;
    };
    let number = &account[10..];
    let mut padded = [b'0'; 10];
    padded[2..].copy_from_slice(bank_and_office);
    control(&padded) == Some(*first) && control(number) == Some(*second)
}

/// The control digit of 10 digits: 11 minus the weighted sum modulo 11, where
/// 11 gives 0 and 10 gives 1.
fn control(digits: &[u8]) -> Option<u8> {
    if digits.len() != WEIGHTS.len() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let sum: u32 = digits
        .iter()
        .zip(WEIGHTS)
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum();
    let control = match 11 - sum % 11 {
        11 => 0,
        10 => 1,
        other => other,
    };
    Some(b'0' + control as u8)
}
