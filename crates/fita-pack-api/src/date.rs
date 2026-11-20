//! The date pattern every pack shares: reads a date as people and systems
//! write it and writes it in ISO 8601, `2024-03-12`, so the same date matches
//! however it was typed.
//!
//! Every pack reads ISO 8601 dates (`2024-03-12`, also with a time such as
//! `2024-03-12T10:30:00Z`), compact ones (`20240312`) and numbers that start
//! with a 4 digit year (`2024/03/12`). A pack gives a [`Reading`] for the
//! rest: the order of day, month and year in its numeric dates, the names of
//! the months in its languages and the words to skip, such as `de` in
//! `12 de marzo de 2024`. With a month name, the 4 digit number is the year
//! and the other the day, so `March 12, 2024` and `12 mar 2024` need no order.
//!
//! Separators are any character that is not a letter or a digit. A time at
//! the end, such as `10:30`, `10:30:00` or `3:45 PM`, is left out, as is the
//! time of an ISO 8601 date, without converting time zones. A two digit year
//! below 70 is in 2000 to 2069, and in 1970 to 1999 otherwise.

use crate::codes::{INVALID_DATE, UNKNOWN_FORMAT};
use crate::{Validation, Warning};

/// Two digit years below this are in the 2000s, the rest in the 1900s.
const PIVOT: u16 = 70;

/// The order of day, month and year in a country's numeric dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// `12/03/2024`, as in most of Europe and Latin America.
    DayMonthYear,
    /// `03/12/2024`, as in the United States.
    MonthDayYear,
    /// `24/03/12`, as in parts of Asia. Dates with a 4 digit year first are
    /// read this way in every order.
    YearMonthDay,
}

/// How a pack reads dates.
pub struct Reading {
    /// The order of numeric dates that do not start with a 4 digit year.
    pub order: Order,
    /// Names and abbreviations of the months, lowercase and without accents,
    /// with their number, such as `("marzo", 3)` and `("mar", 3)`.
    pub months: &'static [(&'static str, u8)],
    /// Words to skip, lowercase and without accents, such as `de`, weekday
    /// names or the `th` of `12th`.
    pub skip: &'static [&'static str],
}

/// A day of the Gregorian calendar, from year 1 to 9999.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

/// Why a value is not a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The value is not written like a date.
    UnknownFormat,
    /// The value is written like a date but that day does not exist, such as
    /// `31/02/2024`.
    InvalidDate,
}

impl Date {
    /// The date, if that day exists.
    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let exists = (1..=9999).contains(&year)
            && (1..=12).contains(&month)
            && day >= 1
            && day <= days_in_month(year, month);
        exists.then_some(Self { year, month, day })
    }

    /// ISO 8601: `2024-03-12`.
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl Reading {
    /// Reads a date. See the module documentation for the rules.
    pub fn read(&self, value: &str) -> Result<Date, Problem> {
        self.read_as(value, self.order)
    }

    /// The date in ISO 8601, or the value unchanged when it is not a date,
    /// for the validator to judge. What a pack's date normalizer returns.
    pub fn normalize(&self, value: &str) -> String {
        self.read(value)
            .map_or_else(|_| value.to_string(), |date| date.iso())
    }

    /// What a pack's date validator returns for a value after
    /// [`Reading::normalize`]: no warnings for a date, `invalid_date` for a
    /// day that does not exist and `unknown_format` for anything else. Dates
    /// have no kinds.
    pub fn validate(&self, value: &str) -> Validation {
        let warning = match self.read(value) {
            Ok(_) => None,
            Err(Problem::InvalidDate) => Some(Warning::new(
                INVALID_DATE,
                "the date is written like one but that day does not exist",
            )),
            Err(Problem::UnknownFormat) => {
                Some(Warning::new(UNKNOWN_FORMAT, "the value is not a date"))
            }
        };
        Validation {
            kind: None,
            warnings: warning.into_iter().collect(),
        }
    }

    /// Whether `value` is a date that says it is written this pack's way:
    /// it names a month in the pack's languages, or it is a numeric date that
    /// only reads as a date in the pack's order, such as `25/03/2024` for
    /// day, month and year. ISO 8601 dates and dates that read the same in
    /// every order say nothing and are not claimed.
    pub fn claims(&self, value: &str) -> bool {
        if self.read(value).is_err() {
            return false;
        }
        let Some(tokens) = self.tokens(value) else {
            return false;
        };
        if tokens.iter().any(|token| matches!(token, Token::Month(_))) {
            return true;
        }
        let others = [
            Order::DayMonthYear,
            Order::MonthDayYear,
            Order::YearMonthDay,
        ];
        others
            .into_iter()
            .filter(|order| *order != self.order)
            .all(|order| self.read_as(value, order).is_err())
    }

    fn read_as(&self, value: &str, order: Order) -> Result<Date, Problem> {
        let value = value.trim();
        if let Some(date) = iso(value) {
            return date.ok_or(Problem::InvalidDate);
        }
        let tokens = self.tokens(value).ok_or(Problem::UnknownFormat)?;
        let (year, month, day) = fields(&tokens, order).ok_or(Problem::UnknownFormat)?;
        Date::new(year, month, day).ok_or(Problem::InvalidDate)
    }

    /// The numbers and month names of a date without its time, or `None`
    /// when it has a word that is neither a month nor one to skip.
    fn tokens<'a>(&self, value: &'a str) -> Option<Vec<Token<'a>>> {
        let mut tokens = Vec::new();
        for piece in split(strip_time(value.trim())) {
            if piece.bytes().all(|b| b.is_ascii_digit()) {
                tokens.push(Token::Number(piece));
                continue;
            }
            let word = fold(piece);
            if self.skip.contains(&word.as_str()) {
                continue;
            }
            let month = self.months.iter().find(|(name, _)| *name == word)?.1;
            tokens.push(Token::Month(month));
        }
        Some(tokens)
    }
}

enum Token<'a> {
    Number(&'a str),
    Month(u8),
}

/// Year, month and day from the tokens of a date, or `None` when they do not
/// make one.
fn fields(tokens: &[Token], order: Order) -> Option<(u16, u8, u8)> {
    let numbers: Vec<&str> = tokens
        .iter()
        .filter_map(|token| match token {
            Token::Number(number) => Some(*number),
            Token::Month(_) => None,
        })
        .collect();
    let months: Vec<u8> = tokens
        .iter()
        .filter_map(|token| match token {
            Token::Month(month) => Some(*month),
            Token::Number(_) => None,
        })
        .collect();
    match (months.as_slice(), numbers.as_slice()) {
        // Compact ISO 8601, `20240312`.
        ([], [compact]) if compact.len() == 8 => {
            let (year, rest) = compact.split_at(4);
            let (month, day) = rest.split_at(2);
            Some((year.parse().ok()?, month.parse().ok()?, day.parse().ok()?))
        }
        ([], [first, second, third]) => {
            let (year, month, day) = if first.len() == 4 {
                (first, second, third)
            } else {
                match order {
                    Order::DayMonthYear => (third, second, first),
                    Order::MonthDayYear => (third, first, second),
                    Order::YearMonthDay => (first, second, third),
                }
            };
            Some((year_of(year)?, short(month)?, short(day)?))
        }
        // A named month: the 4 digit number is the year and the other the
        // day; with two short numbers, the day comes first in every order.
        ([month], [first, second]) => {
            let (day, year) = if first.len() == 4 {
                (second, first)
            } else {
                (first, second)
            };
            Some((year_of(year)?, *month, short(day)?))
        }
        _ => None,
    }
}

/// A year of 4 digits, or of 2 expanded around [`PIVOT`].
fn year_of(text: &str) -> Option<u16> {
    let year: u16 = text.parse().ok()?;
    match text.len() {
        4 => Some(year),
        2 if year < PIVOT => Some(2000 + year),
        2 => Some(1900 + year),
        _ => None,
    }
}

/// A day or month of 1 or 2 digits.
fn short(text: &str) -> Option<u8> {
    (1..=2).contains(&text.len()).then(|| text.parse().ok())?
}

/// An ISO 8601 date, `YYYY-MM-DD`, with an optional time after `T` or a
/// space: `Some(None)` when it has that shape but the day does not exist.
fn iso(value: &str) -> Option<Option<Date>> {
    let bytes = value.as_bytes();
    if bytes.len() < 10 {
        return None;
    }
    let shaped = bytes[..10].iter().enumerate().all(|(i, b)| match i {
        4 | 7 => *b == b'-',
        _ => b.is_ascii_digit(),
    });
    if !shaped {
        return None;
    }
    // The first 10 bytes are ASCII, so byte 10 starts a character.
    let rest = &value[10..];
    let time = |rest: &str| {
        rest.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ':' | '.' | '+' | '-' | 'Z' | 'z'))
    };
    let time_ok = rest.is_empty()
        || rest
            .strip_prefix(['T', 't', ' '])
            .is_some_and(|rest| !rest.is_empty() && time(rest));
    if !time_ok {
        return None;
    }
    let number = |range: std::ops::Range<usize>| value[range].parse().ok();
    Some(Date::new(
        number(0..4)?,
        number(5..7)? as u8,
        number(8..10)? as u8,
    ))
}

/// The value without a time at its end, such as `10:30`, `10:30:00` or
/// `3:45 PM`.
fn strip_time(value: &str) -> &str {
    let mut rest = value.trim_end();
    if let Some(before) = rest
        .strip_suffix("AM")
        .or_else(|| rest.strip_suffix("PM"))
        .or_else(|| rest.strip_suffix("am"))
        .or_else(|| rest.strip_suffix("pm"))
    {
        rest = before.trim_end();
    }
    let last = rest.rsplit(char::is_whitespace).next().unwrap_or("");
    let is_time = last.contains(':')
        && last
            .chars()
            .all(|c| c.is_ascii_digit() || c == ':' || c == '.');
    if is_time {
        rest[..rest.len() - last.len()].trim_end()
    } else {
        value
    }
}

/// The letters and digits of a value, split at every other character and
/// where digits meet letters, as in `12th`.
fn split(value: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = None;
    let mut digits = false;
    for (at, c) in value.char_indices() {
        let is_digit = c.is_ascii_digit();
        let is_part = is_digit || c.is_alphabetic();
        match start {
            Some(from) if !is_part || is_digit != digits => {
                pieces.push(&value[from..at]);
                start = is_part.then_some(at);
            }
            None if is_part => start = Some(at),
            _ => {}
        }
        digits = is_digit;
    }
    if let Some(from) = start {
        pieces.push(&value[from..]);
    }
    pieces
}

/// Lowercase, without accents on vowels.
fn fold(word: &str) -> String {
    word.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            _ => c,
        })
        .collect()
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
