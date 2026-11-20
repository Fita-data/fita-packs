//! The money pattern every pack shares: reads an amount as people and
//! systems write it and writes it in one canonical form, `1234.50 EUR`, so
//! the same amount matches however it was typed.
//!
//! A pack gives a [`Reading`]: its home currency, for amounts written without
//! one, and the symbols and words its country writes for currencies, such as
//! `€`. ISO 4217 codes, such as `USD`, are read by every pack.
//!
//! Separators need no setting. The last of `.` and `,` is the decimal
//! separator when both appear, and a separator that repeats groups
//! thousands. A single separator followed by exactly 3 digits, as in `1,234`,
//! is read by the currency: it groups thousands when the currency has fewer
//! than 3 decimals, so `1,234 €` is 1234 euros, and it is the decimal
//! separator otherwise, so `1,234 KWD` is 1.234 dinars. Spaces, `'` and `’`
//! only group thousands. A minus before or after the amount, or parentheses
//! around it, make it negative.

use crate::Warning;
use crate::codes::{FOREIGN_CURRENCY, INVALID_DECIMALS};
use crate::currency::{self, Currency};

/// How a pack reads amounts.
pub struct Reading {
    /// Currency of amounts written without one.
    pub home: Currency,
    /// Symbols and words the pack's country writes for currencies,
    /// uppercase, such as `("€", EUR)`. They are local conventions: `$` is
    /// the dollar in one country and the peso in another. They are looked up
    /// before ISO 4217 codes, and a final `.` is ignored (`EUR.`).
    pub markers: &'static [(&'static str, Currency)],
}

/// An amount read from a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amount {
    pub negative: bool,
    /// Digits of the integer part, without leading zeros: `0` for none.
    pub units: String,
    /// Digits after the decimal separator, as written.
    pub fraction: String,
    pub currency: Currency,
}

/// Why a value is not an amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The value is not written like an amount.
    UnknownFormat,
    /// The value is an amount, but its currency is neither one of the pack's
    /// markers nor an ISO 4217 code.
    UnknownCurrency,
}

impl Amount {
    /// The canonical form: an optional `-`, the integer digits, a `.` and the
    /// decimals padded or trimmed of zeros to the currency's minor units,
    /// then a space and the ISO 4217 code, such as `-1234.50 EUR` or
    /// `1234 JPY`. Decimals the currency does not have are kept when they
    /// are not zeros, so nothing is lost. Zero has no sign.
    ///
    /// Reading the canonical form gives the same amount. For that, exactly 3
    /// decimals in a currency with fewer get a fourth `0`, as in
    /// `5.1230 EUR`, because `5.123` would read as five thousand.
    pub fn canonical(&self) -> String {
        let minor = usize::from(self.currency.minor_units);
        let mut fraction = self.fraction.trim_end_matches('0').to_string();
        if fraction.len() < minor {
            fraction.extend(std::iter::repeat_n('0', minor - fraction.len()));
        }
        if fraction.len() == 3 && minor < 3 {
            fraction.push('0');
        }
        let is_zero = self.units == "0" && fraction.bytes().all(|b| b == b'0');
        let sign = if self.negative && !is_zero { "-" } else { "" };
        let code = self.currency.code;
        if fraction.is_empty() {
            format!("{sign}{} {code}", self.units)
        } else {
            format!("{sign}{}.{fraction} {code}", self.units)
        }
    }

    /// Whether the amount has decimals, other than zeros, that its currency
    /// does not have, such as `1,005 €`.
    pub fn has_extra_decimals(&self) -> bool {
        self.fraction.trim_end_matches('0').len() > usize::from(self.currency.minor_units)
    }
}

impl Reading {
    /// Reads an amount. See the module documentation for the rules.
    pub fn read(&self, value: &str) -> Result<Amount, Problem> {
        let (negative, marker, number) = split(value.trim()).ok_or(Problem::UnknownFormat)?;
        let currency = match marker {
            None => Some(self.home),
            Some(marker) => self.currency(marker),
        };
        // An unknown currency still needs a well written number to be an
        // amount; its minor units are then unknown, so take the usual 2.
        let minor_units = currency.map_or(2, |currency| currency.minor_units);
        let (units, fraction) = number_parts(number, minor_units).ok_or(Problem::UnknownFormat)?;
        let currency = currency.ok_or(Problem::UnknownCurrency)?;
        Ok(Amount {
            negative,
            units,
            fraction,
            currency,
        })
    }

    /// What every pack warns about an amount it read: `foreign_currency`,
    /// with the country that issues the currency when there is one, and
    /// `invalid_decimals` when it has decimals its currency does not have.
    pub fn check(&self, amount: &Amount) -> Vec<Warning> {
        let mut warnings = Vec::new();
        if amount.currency != self.home {
            let code = amount.currency.code;
            let message = format!("the amount is in another currency, {code}");
            let warning = Warning::new(FOREIGN_CURRENCY, &message);
            warnings.push(match amount.currency.country() {
                Some(country) => warning.in_country(country),
                None => warning,
            });
        }
        warnings.extend(extra_decimals(amount));
        warnings
    }

    /// Whether `value` is an amount that names the home currency with a
    /// symbol, a word or its ISO 4217 code, such as `5 €` or `5.00 EUR` for
    /// the euro. Amounts without a currency say nothing and are not claimed.
    pub fn claims(&self, value: &str) -> bool {
        let Some((_, Some(marker), _)) = split(value.trim()) else {
            return false;
        };
        self.currency(marker) == Some(self.home) && self.read(value).is_ok()
    }

    fn currency(&self, marker: &str) -> Option<Currency> {
        let marker = marker.strip_suffix('.').unwrap_or(marker).to_uppercase();
        self.markers
            .iter()
            .find(|(text, _)| *text == marker)
            .map(|(_, currency)| *currency)
            .or_else(|| currency::find(&marker))
    }
}

/// `invalid_decimals` when the amount has decimals its currency does not have.
fn extra_decimals(amount: &Amount) -> Option<Warning> {
    amount.has_extra_decimals().then(|| {
        Warning::new(
            INVALID_DECIMALS,
            "the amount has more decimals than its currency",
        )
    })
}

/// Splits a value into its sign, its currency marker, if any, and its
/// number, peeling signs and a marker from both ends.
fn split(value: &str) -> Option<(bool, Option<&str>, &str)> {
    let (mut text, mut signs) = match value.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        Some(inner) => (inner.trim(), 1),
        None => (value, 0),
    };
    let mut negative = signs == 1;
    let mut marker = None;
    loop {
        let before = text;
        if let Some((sign, rest)) = strip_sign(text, true) {
            (negative, signs, text) = (negative || sign, signs + 1, rest.trim_start());
        }
        if let Some((sign, rest)) = strip_sign(text, false) {
            (negative, signs, text) = (negative || sign, signs + 1, rest.trim_end());
        }
        if let Some((found, rest)) = strip_marker(text) {
            if marker.replace(found).is_some() {
                return None;
            }
            text = rest.trim();
        }
        if text == before {
            break;
        }
    }
    (signs <= 1).then_some((negative, marker, text))
}

/// A sign at the start (or end) of `text`: whether it is a minus, and the rest.
fn strip_sign(text: &str, start: bool) -> Option<(bool, &str)> {
    let c = if start {
        text.chars().next()?
    } else {
        text.chars().next_back()?
    };
    if !matches!(c, '-' | '−' | '+') {
        return None;
    }
    let rest = if start {
        &text[c.len_utf8()..]
    } else {
        &text[..text.len() - c.len_utf8()]
    };
    Some((c != '+', rest))
}

/// A currency marker at the start or the end of `text`, and the rest.
fn strip_marker(text: &str) -> Option<(&str, &str)> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let leading = chars
        .iter()
        .enumerate()
        .take_while(|(i, (_, c))| is_marker_char(*c, i.checked_sub(1).map(|p| chars[p].1)))
        .count();
    if leading > 0 {
        let end = chars.get(leading).map_or(text.len(), |(at, _)| *at);
        return Some((&text[..end], &text[end..]));
    }
    let trailing = (0..chars.len())
        .rev()
        .take_while(|&i| is_marker_char(chars[i].1, i.checked_sub(1).map(|p| chars[p].1)))
        .count();
    if trailing > 0 {
        let start = chars[chars.len() - trailing].0;
        return Some((&text[start..], &text[..start]));
    }
    None
}

/// Whether `c` can be part of a currency marker such as `€`, `US$` or `EUR.`;
/// `previous` is the character before it. A `.` only ends an abbreviation.
fn is_marker_char(c: char, previous: Option<char>) -> bool {
    match c {
        '.' => previous.is_some_and(char::is_alphabetic),
        '-' | '−' | '+' | '(' | ')' | ',' | '\'' | '’' => false,
        _ => !c.is_ascii_digit() && !c.is_whitespace(),
    }
}

/// The integer digits, without grouping or leading zeros, and the decimals of
/// a number, reading separators as the module documentation says.
fn number_parts(number: &str, minor_units: u8) -> Option<(String, String)> {
    let allowed = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | ' ' | '\'' | '’');
    if !number.chars().all(allowed)
        || !number.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return None;
    }
    let decimal = decimal_separator(number, minor_units)?;
    let (integer, fraction) = match decimal {
        Some(separator) => number.rsplit_once(separator)?,
        None => (number, ""),
    };
    if decimal.is_some() && (fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let digits = integer_digits(integer, decimal.is_some())?;
    let units = digits.trim_start_matches('0');
    let units = if units.is_empty() { "0" } else { units };
    Some((units.to_string(), fraction.to_string()))
}

/// Which of `.` and `,` is the decimal separator, if any. `None` inside the
/// option means the number has no decimals; an outer `None`, that the
/// separators make no sense.
fn decimal_separator(number: &str, minor_units: u8) -> Option<Option<char>> {
    let count = |c: char| number.matches(c).count();
    let (dots, commas) = (count('.'), count(','));
    let last = |c: char| number.rfind(c);
    Some(match (dots, commas) {
        (0, 0) => None,
        (_, _) if dots > 0 && commas > 0 => {
            let decimal = if last('.') > last(',') { '.' } else { ',' };
            if count(decimal) != 1 {
                return None;
            }
            Some(decimal)
        }
        _ => {
            let separator = if dots > 0 { '.' } else { ',' };
            if count(separator) > 1 {
                None
            } else {
                let after = number.len() - last(separator)? - 1;
                let groups = after == 3 && is_grouped(number, separator);
                if groups && usize::from(minor_units) < 3 {
                    None
                } else {
                    Some(separator)
                }
            }
        }
    })
}

/// The digits of an integer part, checking its thousands groups. An empty
/// integer part is allowed before decimals, as in `,50`.
fn integer_digits(integer: &str, has_decimals: bool) -> Option<String> {
    if integer.is_empty() {
        return has_decimals.then(|| "0".to_string());
    }
    let separators: Vec<char> = integer.chars().filter(|c| !c.is_ascii_digit()).collect();
    match separators.first() {
        None => Some(integer.to_string()),
        Some(&separator) => is_grouped(integer, separator)
            .then(|| integer.chars().filter(char::is_ascii_digit).collect()),
    }
}

/// Whether `integer` is digits in thousands groups separated only by
/// `separator`: a first group of 1 to 3 digits not starting with 0, then
/// groups of 3.
fn is_grouped(integer: &str, separator: char) -> bool {
    let mut groups = integer.split(separator);
    let first = groups.next().unwrap_or_default();
    let first_ok = (1..=3).contains(&first.len())
        && first.bytes().all(|b| b.is_ascii_digit())
        && !first.starts_with('0');
    first_ok && groups.all(|group| group.len() == 3 && group.bytes().all(|b| b.is_ascii_digit()))
}
