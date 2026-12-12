//! Ruby's conversions from String to numbers: the strict `Integer()` and
//! `Float()`, and the lenient `String#to_i` and `String#to_f`.

pub use flay_core::ruby_format::string_inspect;

/// `Integer(text)`: the whole text must be an integer, with optional
/// surrounding whitespace and sign, single underscores between digits, and
/// a `0x`, `0b`, `0o`, `0d` or `0` (octal) prefix. `None` where Ruby raises
/// `ArgumentError`. Values beyond `i64` saturate.
pub fn integer_strict(text: &str) -> Option<i64> {
    let trimmed = text.trim_matches(is_ruby_space);
    let (negative, unsigned) = split_sign(trimmed);
    let lower = unsigned.to_ascii_lowercase();
    let (radix, digits) = if let Some(rest) = lower.strip_prefix("0x") {
        (16, rest)
    } else if let Some(rest) = lower.strip_prefix("0b") {
        (2, rest)
    } else if let Some(rest) = lower.strip_prefix("0o") {
        (8, rest)
    } else if let Some(rest) = lower.strip_prefix("0d") {
        (10, rest)
    } else if lower.len() > 1 && lower.starts_with('0') {
        (8, lower.as_str())
    } else {
        (10, lower.as_str())
    };
    let value = parse_digits(digits, radix)?;
    Some(if negative {
        value.saturating_neg()
    } else {
        value
    })
}

/// Digits in `radix` with single underscores between them.
fn parse_digits(digits: &str, radix: u32) -> Option<i64> {
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return None;
    }
    let mut value: i64 = 0;
    for c in digits.chars().filter(|c| *c != '_') {
        let digit = c.to_digit(radix)?;
        value = value
            .saturating_mul(i64::from(radix))
            .saturating_add(i64::from(digit));
    }
    Some(value)
}

/// `Float(text)`: the whole text must be a decimal float (digits with
/// single underscores, an optional fraction and exponent; a leading `.` is
/// allowed, a trailing one is not) or a `0x` hexadecimal float, with
/// optional surrounding whitespace and sign. `None` where Ruby raises
/// `ArgumentError`.
pub fn float_strict(text: &str) -> Option<f64> {
    let trimmed = text.trim_matches(is_ruby_space);
    let (negative, unsigned) = split_sign(trimmed);
    let value = if unsigned.len() > 2 && unsigned[..2].eq_ignore_ascii_case("0x") {
        hexadecimal_float(&unsigned[2..])?
    } else {
        let (number, consumed) = decimal_prefix(unsigned);
        if consumed == 0 || consumed != unsigned.len() {
            return None;
        }
        number
    };
    Some(if negative { -value } else { value })
}

/// `String#to_f`: the longest decimal float at the start (after
/// whitespace), or 0.0.
pub fn to_f(text: &str) -> f64 {
    let trimmed = text.trim_start_matches(is_ruby_space);
    let (negative, unsigned) = split_sign(trimmed);
    let (value, consumed) = decimal_prefix(unsigned);
    match (consumed, negative) {
        (0, _) => 0.0,
        (_, true) => -value,
        (_, false) => value,
    }
}

/// `String#to_i`: the leading decimal integer, after whitespace, or 0.
pub fn to_i(text: &str) -> i64 {
    let trimmed = text.trim_start_matches(is_ruby_space);
    let (negative, unsigned) = split_sign(trimmed);
    let end = digits_end(unsigned, 0);
    let value = parse_digits(&unsigned[..end], 10).unwrap_or(0);
    if negative {
        -value
    } else {
        value
    }
}

fn is_ruby_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r')
}

fn split_sign(text: &str) -> (bool, &str) {
    match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    }
}

/// The end of a run of decimal digits with single underscores between them
/// starting at `start` (`start` when there is none).
fn digits_end(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    let mut end = start;
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'0'..=b'9' => {
                i += 1;
                end = i;
            }
            b'_' if i > start
                && bytes[i - 1].is_ascii_digit()
                && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) =>
            {
                i += 1
            }
            _ => break,
        }
    }
    end
}

/// The decimal float at the start of `text` (unsigned) and how many bytes
/// it takes; `(0.0, 0)` when there is none.
fn decimal_prefix(text: &str) -> (f64, usize) {
    let bytes = text.as_bytes();
    let integer_end = digits_end(text, 0);
    let mut end = integer_end;
    if bytes.get(end) == Some(&b'.') {
        let fraction_end = digits_end(text, end + 1);
        if fraction_end > end + 1 {
            end = fraction_end;
        }
    }
    if end == 0 {
        return (0.0, 0);
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let mut exponent_start = end + 1;
        if matches!(bytes.get(exponent_start), Some(b'+' | b'-')) {
            exponent_start += 1;
        }
        let exponent_end = digits_end(text, exponent_start);
        if exponent_end > exponent_start {
            end = exponent_end;
        }
    }
    let cleaned: String = text[..end].chars().filter(|c| *c != '_').collect();
    let cleaned = if cleaned.starts_with('.') {
        format!("0{cleaned}")
    } else {
        cleaned
    };
    (cleaned.parse().expect("validated float syntax"), end)
}

/// The digits of a `0x` float after the prefix: hexadecimal digits, an
/// optional fraction and an optional `p` binary exponent.
fn hexadecimal_float(text: &str) -> Option<f64> {
    let (mantissa, exponent) = match text.find(['p', 'P']) {
        Some(index) => (&text[..index], Some(&text[index + 1..])),
        None => (text, None),
    };
    let (integer, fraction) = match mantissa.split_once('.') {
        Some((integer, fraction)) => (integer, fraction),
        None => (mantissa, ""),
    };
    if integer.is_empty()
        || !integer.chars().all(|c| c.is_ascii_hexdigit())
        || !fraction.chars().all(|c| c.is_ascii_hexdigit())
    {
        return None;
    }
    let mut value = 0.0;
    for c in integer.chars() {
        value = value * 16.0 + f64::from(c.to_digit(16)?);
    }
    let mut scale = 1.0 / 16.0;
    for c in fraction.chars() {
        value += f64::from(c.to_digit(16)?) * scale;
        scale /= 16.0;
    }
    if let Some(exponent) = exponent {
        let (negative, digits) = split_sign(exponent);
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let power: i32 = digits.parse().ok()?;
        value *= 2f64.powi(if negative { -power } else { power });
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected values from Ruby 3.3.
    #[test]
    fn integer_follows_ruby() {
        let valid: &[(&str, i64)] = &[
            ("1", 1),
            (" 12 ", 12),
            ("+3", 3),
            ("-4", -4),
            ("010", 8),
            ("0x1A", 26),
            ("0b11", 3),
            ("0o17", 15),
            ("0d19", 19),
            ("1_000", 1000),
            ("0", 0),
            ("00", 0),
            ("0_7", 7),
        ];
        for &(text, expected) in valid {
            assert_eq!(integer_strict(text), Some(expected), "Integer({text:?})");
        }
        for text in [
            "1__0", "_1", "1_", "1.5", "", " ", "abc", "08", "12abc", "1e3",
        ] {
            assert_eq!(integer_strict(text), None, "Integer({text:?})");
        }
    }

    #[test]
    fn float_follows_ruby() {
        let valid: &[(&str, f64)] = &[
            ("1", 1.0),
            ("1.5", 1.5),
            (" 1.5 ", 1.5),
            (".5", 0.5),
            ("1e3", 1000.0),
            ("1E-2", 0.01),
            ("1_000.5", 1000.5),
            ("0x1A", 26.0),
            ("0x1.8p1", 3.0),
            ("-2.5", -2.5),
            ("+.5", 0.5),
            ("08", 8.0),
        ];
        for &(text, expected) in valid {
            assert_eq!(float_strict(text), Some(expected), "Float({text:?})");
        }
        for text in [
            "5.", "1__0", "abc", "", "Infinity", "NaN", "1.5x", "1_.5", "1._5", "0b11", "1e", "1e+",
        ] {
            assert_eq!(float_strict(text), None, "Float({text:?})");
        }
    }

    #[test]
    fn to_f_follows_ruby() {
        let cases: &[(&str, f64)] = &[
            ("80", 80.0),
            ("80abc", 80.0),
            ("abc", 0.0),
            ("1e5", 100000.0),
            ("_1", 0.0),
            ("1_0", 10.0),
            (" 7.5", 7.5),
            (".5", 0.5),
            ("0x1A", 0.0),
            ("-3.2e1x", -32.0),
            ("1__2", 1.0),
            ("5.", 5.0),
        ];
        for &(text, expected) in cases {
            assert_eq!(to_f(text), expected, "{text:?}.to_f");
        }
    }

    #[test]
    fn to_i_reads_the_leading_integer() {
        assert_eq!(to_i("12"), 12);
        assert_eq!(to_i(" -3x"), -3);
        assert_eq!(to_i("1_000"), 1000);
        assert_eq!(to_i("x"), 0);
    }
}
