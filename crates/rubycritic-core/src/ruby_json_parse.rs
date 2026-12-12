//! `JSON.parse(source)` from the json gem 3.2.0 (the version in
//! RubyCritic's `Gemfile.lock`), called with no options, for a UTF-8
//! source: the C extension's `cParser_parse` in `ext/json/ext/parser/parser.c`
//! with the default `JSON_ParserConfig` (`max_nesting` 100, everything else
//! off: no comments, `NaN`, trailing commas, control characters, invalid
//! escapes or duplicate keys).
//!
//! The source is parsed as it is: a byte order mark is an unexpected
//! character, and invalid UTF-8 is kept inside strings and quoted raw in
//! error messages. `JSON.parse` writes nothing to stderr with these options
//! (the `Float out of range` warning of `rb_cstr_to_dbl` needs `$VERBOSE`).

use std::collections::HashSet;

/// A parsed value, as the Ruby object `JSON.parse` returns.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Nil,
    Bool(bool),
    /// An `Integer` that fits in `i64`.
    Integer(i64),
    /// An `Integer` outside `i64`, as its decimal digits.
    BigInteger(String),
    Float(f64),
    /// A UTF-8 tagged `String`; the bytes may be invalid UTF-8.
    String(Vec<u8>),
    Array(Vec<JsonValue>),
    /// A `Hash` in insertion order. Keys are unique: `JSON.parse` raises on
    /// a duplicate key instead of replacing the value.
    Hash(Vec<(Vec<u8>, JsonValue)>),
}

/// The exception `JSON.parse` raises. Both classes are `JSON::ParserError`
/// or a subclass of it, so `rescue JSON::ParserError` catches every error
/// returned here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParserError {
    /// `"JSON::ParserError"`, or `"JSON::NestingError"` (a subclass) for
    /// nesting deeper than 100.
    pub class_name: &'static str,
    /// The exception's `message`, byte for byte. It quotes source bytes, so
    /// it is invalid UTF-8 when they are.
    pub message: Vec<u8>,
}

impl ParserError {
    /// Whether `rescue JSON::ParserError` catches the error: the class is
    /// `JSON::ParserError` or a subclass of it.
    pub fn is_parser_error(&self) -> bool {
        matches!(self.class_name, "JSON::ParserError" | "JSON::NestingError")
    }
}

/// `JSON.parse(source)` for a UTF-8 tagged String with these bytes.
pub fn parse(source: &[u8]) -> Result<JsonValue, ParserError> {
    let mut parser = Parser {
        source,
        cursor: 0,
        nesting: 0,
    };
    let value = parser.parse_value()?;
    parser.skip_whitespace()?;
    if parser.cursor < source.len() {
        return Err(parser.error_with_fragment("unexpected token at end of stream ", parser.cursor));
    }
    Ok(value)
}

/// `JSON_ParserConfig#max_nesting` when `JSON.parse` gets no options.
const MAX_NESTING: u32 = 100;

/// `PARSE_ERROR_FRAGMENT_LEN`: how many source bytes an error message
/// quotes at most.
const FRAGMENT_LENGTH: usize = 32;

/// `MAX_FAST_INTEGER_SIZE` + 1: floats with more significant digits than
/// this (counting leading zeros) are read with `rb_cstr_to_dbl`.
const MAX_FAST_FLOAT_DIGITS: usize = 18;

struct Parser<'a> {
    source: &'a [u8],
    cursor: usize,
    /// `current_nesting`: how many non-empty arrays and objects are open.
    nesting: u32,
}

impl Parser<'_> {
    /// The byte at `index`, or 0 past the end, as `peek` and the NUL that
    /// terminates every Ruby String give.
    fn byte_at(&self, index: usize) -> u8 {
        self.source.get(index).copied().unwrap_or(0)
    }

    fn peek(&self) -> u8 {
        self.byte_at(self.cursor)
    }

    fn at_end(&self) -> bool {
        self.cursor >= self.source.len()
    }

    /// The `JSON_PHASE_VALUE` branch of `json_parse_any`.
    fn parse_value(&mut self) -> Result<JsonValue, ParserError> {
        self.skip_whitespace()?;
        match self.peek() {
            b'n' => self.parse_keyword(b"null", JsonValue::Nil),
            b't' => self.parse_keyword(b"true", JsonValue::Bool(true)),
            b'f' => self.parse_keyword(b"false", JsonValue::Bool(false)),
            // `NaN` and `Infinity` need `allow_nan`.
            b'N' | b'I' => Err(self.error_with_fragment("unexpected token ", self.cursor)),
            b'-' | b'0'..=b'9' => {
                let start = self.cursor;
                self.parse_number()
                    .ok_or_else(|| self.error_with_fragment("invalid number: ", start))
            }
            b'"' => Ok(JsonValue::String(self.parse_string()?)),
            b'[' => self.parse_array(),
            b'{' => self.parse_object(),
            0 if self.at_end() => Err(self.error("unexpected end of input", self.cursor)),
            0 => Err(self.error_with_fragment("unexpected NULL byte: ", self.cursor)),
            _ => Err(self.error_with_fragment("unexpected character: ", self.cursor)),
        }
    }

    /// `json_eat_whitespace`: spaces, tabs, carriage returns and newlines.
    /// A `/` starts a comment, which `allow_comments` would skip.
    fn skip_whitespace(&mut self) -> Result<(), ParserError> {
        loop {
            match self.peek() {
                b' ' | b'\t' | b'\r' | b'\n' => self.cursor += 1,
                b'/' => return Err(self.error_with_fragment("unexpected token ", self.cursor)),
                _ => return Ok(()),
            }
        }
    }

    /// `json_match_keyword`: only the keyword's bytes are checked, so
    /// `truex` is `true` followed by an unexpected `x`.
    fn parse_keyword(
        &mut self,
        keyword: &[u8],
        value: JsonValue,
    ) -> Result<JsonValue, ParserError> {
        if self.source[self.cursor..].starts_with(keyword) {
            self.cursor += keyword.len();
            Ok(value)
        } else {
            Err(self.error_with_fragment("unexpected token ", self.cursor))
        }
    }

    /// `json_parse_number`: `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?`,
    /// or `None` where it returns `Qundef` (the caller then raises `invalid
    /// number`). The cursor stops after the digits it read either way.
    fn parse_number(&mut self) -> Option<JsonValue> {
        let start = self.cursor;
        let negative = self.peek() == b'-';
        if negative {
            self.cursor += 1;
        }
        let first_digit = self.peek();
        let integer_digits = self.skip_digits();
        if (first_digit == b'0' && integer_digits > 1) || (negative && integer_digits == 0) {
            return None;
        }
        let mut fraction_digits = None;
        if self.peek() == b'.' {
            self.cursor += 1;
            let digits = self.skip_digits();
            if digits == 0 {
                return None;
            }
            fraction_digits = Some(digits);
        }
        let mut exponent = None;
        if matches!(self.peek(), b'e' | b'E') {
            self.cursor += 1;
            let negative_exponent = self.peek() == b'-';
            if matches!(self.peek(), b'-' | b'+') {
                self.cursor += 1;
            }
            let digits_start = self.cursor;
            let digits = self.skip_digits();
            if digits == 0 {
                return None;
            }
            exponent = Some(saturated_exponent(
                &self.source[digits_start..self.cursor],
                negative_exponent,
            ));
        }
        let text = &self.source[start..self.cursor];
        if fraction_digits.is_none() && exponent.is_none() {
            return Some(decode_integer(text));
        }
        let mantissa_digits = integer_digits + fraction_digits.unwrap_or(0);
        let exponent = exponent.unwrap_or(0) - fraction_digits.unwrap_or(0) as i64;
        Some(JsonValue::Float(decode_float(
            text,
            negative,
            mantissa_digits,
            exponent,
        )))
    }

    fn skip_digits(&mut self) -> usize {
        let start = self.cursor;
        while self.peek().is_ascii_digit() {
            self.cursor += 1;
        }
        self.cursor - start
    }

    /// `json_parse_string`: the bytes between the quotes, unescaped. Raw
    /// control characters are rejected while looking for the closing quote;
    /// escapes only once it is found (`json_string_unescape`).
    fn parse_string(&mut self) -> Result<Vec<u8>, ParserError> {
        self.cursor += 1;
        let start = self.cursor;
        loop {
            match self.source.get(self.cursor) {
                None => {
                    // A backslash as the last byte skips past the end.
                    self.cursor = self.source.len();
                    return Err(
                        self.error("unexpected end of input, expected closing \"", self.cursor)
                    );
                }
                Some(b'"') => break,
                Some(b'\\') => self.cursor += 2,
                Some(&byte) if byte < 0x20 => {
                    return Err(self.error_with_fragment(
                        "invalid ASCII control character in string: ",
                        self.cursor,
                    ));
                }
                Some(_) => self.cursor += 1,
            }
        }
        let end = self.cursor;
        self.cursor += 1;
        self.unescape(start, end)
    }

    /// `json_string_unescape`. The surrogate errors point at
    /// `pending_start`, the first byte not yet copied to the result (the
    /// string's start or the end of the previous escape), as the C code's
    /// `p` does.
    fn unescape(&self, start: usize, end: usize) -> Result<Vec<u8>, ParserError> {
        let mut result = Vec::with_capacity(end - start);
        let mut pending_start = start;
        let mut search_from = start;
        while let Some(offset) = self.source[search_from..end]
            .iter()
            .position(|&byte| byte == b'\\')
        {
            let backslash = search_from + offset;
            result.extend_from_slice(&self.source[pending_start..backslash]);
            let escaped = self.source[backslash + 1];
            let mut escape_end = backslash + 2;
            match escaped {
                // Not copied yet: the escaped byte starts the next pending run.
                b'"' | b'/' => {
                    pending_start = backslash + 1;
                    search_from = escape_end;
                    continue;
                }
                b'\\' => result.push(b'\\'),
                b'n' => result.push(b'\n'),
                b'r' => result.push(b'\r'),
                b't' => result.push(b'\t'),
                b'b' => result.push(0x08),
                b'f' => result.push(0x0c),
                b'u' => {
                    let mut code_point = self.unicode_escape(backslash, end)?;
                    escape_end = backslash + 6;
                    if is_leading_surrogate(code_point) {
                        let followed_by_escape =
                            escape_end + 6 <= end && self.source[escape_end..].starts_with(b"\\u");
                        if !followed_by_escape {
                            return Err(self.error_with_fragment(
                                "incomplete surrogate pair at ",
                                pending_start,
                            ));
                        }
                        let trailing = self.unicode_escape(escape_end, end)?;
                        if !is_trailing_surrogate(trailing) {
                            return Err(self
                                .error_with_fragment("invalid surrogate pair at ", pending_start));
                        }
                        code_point = 0x10000 + ((code_point - 0xD800) << 10) + (trailing - 0xDC00);
                        escape_end += 6;
                    } else if is_trailing_surrogate(code_point) {
                        return Err(self.error_with_fragment(
                            "unpaired trailing surrogate at ",
                            pending_start,
                        ));
                    }
                    let character =
                        char::from_u32(code_point).expect("surrogates are rejected above");
                    result.extend_from_slice(character.encode_utf8(&mut [0; 4]).as_bytes());
                }
                b'\n' => {
                    return Err(self.error_with_fragment(
                        "Invalid unescaped newline character (\\n) in string: ",
                        backslash,
                    ));
                }
                0 => {
                    return Err(self.error_with_fragment(
                        "Invalid unescaped NULL character (\\0) in string: ",
                        backslash,
                    ));
                }
                byte if byte < 0x20 => {
                    return Err(self.error_with_fragment(
                        "invalid ASCII control character in string: ",
                        backslash,
                    ));
                }
                _ => {
                    return Err(
                        self.error_with_fragment("invalid escape character in string: ", backslash)
                    )
                }
            }
            pending_start = escape_end;
            search_from = escape_end;
        }
        result.extend_from_slice(&self.source[pending_start..end]);
        Ok(result)
    }

    /// `unescape_unicode`: the four hexadecimal digits after the `\u` at
    /// `backslash`, which must end before the closing quote at `end`.
    fn unicode_escape(&self, backslash: usize, end: usize) -> Result<u32, ParserError> {
        let digits = backslash + 2;
        let hexadecimal = self
            .source
            .get(digits..digits + 4)
            .filter(|_| digits + 4 <= end);
        let code_point = hexadecimal
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .filter(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .and_then(|digits| u32::from_str_radix(digits, 16).ok());
        code_point.ok_or_else(|| {
            self.error_with_fragment(
                "incomplete unicode character escape sequence at ",
                backslash,
            )
        })
    }

    /// The `[` cases of `json_parse_any`. An empty array is closed before
    /// the nesting depth is counted.
    fn parse_array(&mut self) -> Result<JsonValue, ParserError> {
        self.cursor += 1;
        self.skip_whitespace()?;
        if self.peek() == b']' {
            self.cursor += 1;
            return Ok(JsonValue::Array(Vec::new()));
        }
        self.enter_container()?;
        let mut values = Vec::new();
        loop {
            values.push(self.parse_value()?);
            self.skip_whitespace()?;
            match self.peek() {
                b',' => self.cursor += 1,
                b']' => break,
                _ => return Err(self.error("expected ',' or ']' after array value", self.cursor)),
            }
        }
        self.cursor += 1;
        self.nesting -= 1;
        Ok(JsonValue::Array(values))
    }

    /// The `{` cases of `json_parse_any`. The messages for a missing key or
    /// colon differ between the first pair and later ones. Duplicate keys
    /// are looked for once the object is closed, and reported at its `{`.
    fn parse_object(&mut self) -> Result<JsonValue, ParserError> {
        let object_start = self.cursor;
        self.cursor += 1;
        self.skip_whitespace()?;
        if self.peek() == b'}' {
            self.cursor += 1;
            return Ok(JsonValue::Hash(Vec::new()));
        }
        self.enter_container()?;
        let mut pairs = Vec::new();
        loop {
            let first_pair = pairs.is_empty();
            self.skip_whitespace()?;
            if self.peek() != b'"' {
                let message = if first_pair {
                    "expected object key, got "
                } else {
                    "expected object key, got: "
                };
                return Err(self.error_with_fragment(message, self.cursor));
            }
            let key = self.parse_string()?;
            self.skip_whitespace()?;
            if self.peek() != b':' {
                return Err(if first_pair {
                    self.error("expected ':' after object key", self.cursor)
                } else {
                    self.error_with_fragment("expected ':' after object key, got: ", self.cursor)
                });
            }
            self.cursor += 1;
            let value = self.parse_value()?;
            pairs.push((key, value));
            self.skip_whitespace()?;
            match self.peek() {
                b',' => self.cursor += 1,
                b'}' => break,
                _ => {
                    return Err(self.error_with_fragment(
                        "expected ',' or '}' after object value, got: ",
                        self.cursor,
                    ));
                }
            }
        }
        self.cursor += 1;
        self.nesting -= 1;
        if let Some(key) = first_duplicate_key(&pairs) {
            let mut message = b"duplicate key ".to_vec();
            message.extend_from_slice(string_inspect(key).as_bytes());
            return Err(self.error_message(message, object_start));
        }
        Ok(JsonValue::Hash(pairs))
    }

    /// Counts a non-empty container, raising `JSON::NestingError` past
    /// `max_nesting`.
    fn enter_container(&mut self) -> Result<(), ParserError> {
        self.nesting += 1;
        if self.nesting > MAX_NESTING {
            return Err(ParserError {
                class_name: "JSON::NestingError",
                message: format!("nesting of {} is too deep", self.nesting).into_bytes(),
            });
        }
        Ok(())
    }

    /// `raise_parse_error` for a format without `%s`.
    fn error(&self, message: &str, at: usize) -> ParserError {
        self.error_message(message.as_bytes().to_vec(), at)
    }

    /// `raise_parse_error` for a format ending in `%s`: `prefix` followed by
    /// the source at `at` (`build_parse_error_message`).
    fn error_with_fragment(&self, prefix: &str, at: usize) -> ParserError {
        let mut message = prefix.as_bytes().to_vec();
        message.extend_from_slice(&self.fragment(at));
        self.error_message(message, at)
    }

    /// The message followed by ` at line L column C` for the position `at`.
    fn error_message(&self, mut message: Vec<u8>, at: usize) -> ParserError {
        let (line, column) = self.line_and_column(at);
        message.extend_from_slice(format!(" at line {line} column {column}").as_bytes());
        ParserError {
            class_name: "JSON::ParserError",
            message,
        }
    }

    /// `build_parse_error_message`'s `%s` argument: `EOF` at the end;
    /// otherwise up to 32 bytes from `at`, stopping before a NUL, newline,
    /// space, tab or carriage return, quoted with `'`. When the 32-byte
    /// limit splits a multibyte character, its bytes are dropped (all 32 of
    /// them for a run of continuation bytes, leaving `''`). When the first
    /// byte already stops the excerpt, the C code passes the source pointer
    /// itself, so `%s` prints the rest of the source up to its first NUL.
    fn fragment(&self, at: usize) -> Vec<u8> {
        if at >= self.source.len() {
            return b"EOF".to_vec();
        }
        let mut length = 0;
        while length < FRAGMENT_LENGTH
            && !matches!(self.byte_at(at + length), 0 | b'\n' | b' ' | b'\t' | b'\r')
        {
            length += 1;
        }
        let rest = &self.source[at..];
        if length == 0 {
            let until_nul = rest
                .iter()
                .position(|&byte| byte == 0)
                .unwrap_or(rest.len());
            return rest[..until_nul].to_vec();
        }
        if length == FRAGMENT_LENGTH {
            while length > 0 && is_continuation_byte(self.byte_at(at + length)) {
                length -= 1;
            }
        }
        let mut quoted = vec![b'\''];
        quoted.extend_from_slice(&rest[..length]);
        quoted.push(b'\'');
        quoted
    }

    /// `cursor_position`: the 1-based line, and the 1-based column counted
    /// in characters with `rb_enc_strlen`, where each byte of invalid UTF-8
    /// counts as one character.
    fn line_and_column(&self, at: usize) -> (usize, usize) {
        let before = &self.source[..at];
        let line_start = before
            .iter()
            .rposition(|&byte| byte == b'\n')
            .map_or(0, |newline| newline + 1);
        let line = 1 + before.iter().filter(|&&byte| byte == b'\n').count();
        (line, utf8_character_count(&before[line_start..]) + 1)
    }
}

/// The exponent `json_parse_number` gives `json_decode_float` before the
/// fraction digits are subtracted: `INT32_MIN` or `INT32_MAX` for 20 or
/// more digits or a value past `INT64_MAX`.
fn saturated_exponent(digits: &[u8], negative: bool) -> i64 {
    let value = std::str::from_utf8(digits)
        .ok()
        .and_then(|digits| digits.parse::<i64>().ok());
    match value {
        Some(value) if digits.len() < 20 => {
            if negative {
                -value
            } else {
                value
            }
        }
        _ if negative => i32::MIN.into(),
        _ => i32::MAX.into(),
    }
}

/// `json_decode_integer`: an `Integer` of any size.
fn decode_integer(text: &[u8]) -> JsonValue {
    let text = std::str::from_utf8(text).expect("validated digits");
    match text.parse() {
        Ok(value) => JsonValue::Integer(value),
        Err(_) => JsonValue::BigInteger(text.to_string()),
    }
}

/// `json_decode_float`: the exponent is first checked against the `int32`
/// range (so `0e2147483647` is `Infinity`), then values that certainly
/// underflow are zero, and the rest are rounded correctly, by `ffp_s2d`
/// for up to 18 significant digits or by `rb_cstr_to_dbl` otherwise.
fn decode_float(text: &[u8], negative: bool, mantissa_digits: usize, exponent: i64) -> f64 {
    let signed = |value: f64| if negative { -value } else { value };
    if exponent >= i32::MAX.into() {
        return signed(f64::INFINITY);
    }
    if exponent <= i32::MIN.into() {
        return signed(0.0);
    }
    let magnitude = mantissa_digits as i64 + exponent;
    if mantissa_digits > MAX_FAST_FLOAT_DIGITS || magnitude < -307 {
        if magnitude < -324 {
            return signed(0.0);
        }
        return ruby_strtod(text);
    }
    let digits: String = text
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .take(mantissa_digits)
        .map(|&byte| byte as char)
        .collect();
    signed(
        format!("{digits}e{exponent}")
            .parse()
            .expect("valid float syntax"),
    )
}

/// `ruby_strtod` (David Gay's `strtod` in Ruby's `missing/dtoa.c`), as
/// `rb_cstr_to_dbl` calls it for a JSON number: correctly rounded, except
/// that fraction digits are ignored once more than 60 significant digits
/// are kept, and an exponent of 9 or more digits or beyond 19999 counts as
/// 19999.
///
/// Not reproduced: a value exactly halfway between two subnormal floats
/// (which takes at least 751 significant digits, all before the decimal
/// point to escape the 60-digit limit) is rounded to even here, while
/// Ruby's correction loop usually rounds it toward zero.
fn ruby_strtod(text: &[u8]) -> f64 {
    const MAX_FRACTION_SIGNIFICANT_DIGITS: usize = 60;
    let text = std::str::from_utf8(text).expect("validated number");
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(unsigned) => (true, unsigned),
        None => (false, text),
    };
    let (mantissa, exponent_text) = match unsigned.find(['e', 'E']) {
        Some(index) => (&unsigned[..index], Some(&unsigned[index + 1..])),
        None => (unsigned, None),
    };
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut digits = integer.trim_start_matches('0').to_string();
    let mut fraction_digits_kept: i64 = 0;
    let mut pending_zeros = 0;
    for digit in fraction.chars() {
        pending_zeros += 1;
        if digits.len() > MAX_FRACTION_SIGNIFICANT_DIGITS {
            continue;
        }
        if digit != '0' {
            if !digits.is_empty() {
                digits.extend(std::iter::repeat_n('0', pending_zeros - 1));
            }
            digits.push(digit);
            fraction_digits_kept += pending_zeros as i64;
            pending_zeros = 0;
        }
    }
    let exponent = exponent_text.map_or(0, |exponent_text| {
        let (negative_exponent, exponent_digits) = match exponent_text.as_bytes()[0] {
            b'-' => (true, &exponent_text[1..]),
            b'+' => (false, &exponent_text[1..]),
            _ => (false, exponent_text),
        };
        let significant = exponent_digits.trim_start_matches('0');
        let value = if significant.len() > 8 {
            19999
        } else {
            significant.parse::<i64>().unwrap_or(0).min(19999)
        };
        if negative_exponent {
            -value
        } else {
            value
        }
    });
    let magnitude: f64 = if digits.is_empty() {
        0.0
    } else {
        format!("{digits}e{}", exponent - fraction_digits_kept)
            .parse()
            .expect("valid float syntax")
    };
    if negative {
        -magnitude
    } else {
        magnitude
    }
}

fn is_leading_surrogate(code_point: u32) -> bool {
    (0xD800..0xDC00).contains(&code_point)
}

fn is_trailing_surrogate(code_point: u32) -> bool {
    (0xDC00..0xE000).contains(&code_point)
}

fn is_continuation_byte(byte: u8) -> bool {
    (0x80..0xC0).contains(&byte)
}

/// `json_find_duplicated_key`: the first key that an earlier pair already
/// used.
fn first_duplicate_key(pairs: &[(Vec<u8>, JsonValue)]) -> Option<&[u8]> {
    let mut seen = HashSet::new();
    pairs
        .iter()
        .map(|(key, _)| key.as_slice())
        .find(|key| !seen.insert(*key))
}

/// The UTF-8 sequences in `bytes`, each a valid character (`Ok`) or a single
/// byte that does not start one (`Err`), as Ruby's `rb_enc_mbclen` steps
/// through a UTF-8 String.
fn utf8_characters(bytes: &[u8]) -> impl Iterator<Item = Result<char, u8>> + '_ {
    let mut rest = bytes;
    std::iter::from_fn(move || {
        let first = *rest.first()?;
        let valid_length =
            (1..=rest.len().min(4)).find(|&length| std::str::from_utf8(&rest[..length]).is_ok());
        match valid_length {
            Some(length) => {
                let character = std::str::from_utf8(&rest[..length])
                    .unwrap()
                    .chars()
                    .next()
                    .unwrap();
                rest = &rest[length..];
                Some(Ok(character))
            }
            None => {
                rest = &rest[1..];
                Some(Err(first))
            }
        }
    })
}

fn utf8_character_count(bytes: &[u8]) -> usize {
    utf8_characters(bytes).count()
}

/// `String#inspect` for a UTF-8 String when `Encoding.default_external` is
/// UTF-8 (`rb_str_inspect`): invalid bytes as `\xHH`, characters that are
/// not printable as `\uHHHH` or `\u{HHHHH}`.
fn string_inspect(bytes: &[u8]) -> String {
    let mut inspected = String::from("\"");
    let mut characters = utf8_characters(bytes).peekable();
    while let Some(character) = characters.next() {
        let character = match character {
            Ok(character) => character,
            Err(byte) => {
                inspected.push_str(&format!("\\x{byte:02X}"));
                continue;
            }
        };
        match character {
            '"' => inspected.push_str("\\\""),
            '\\' => inspected.push_str("\\\\"),
            '#' if matches!(characters.peek(), Some(Ok('$' | '@' | '{'))) => {
                inspected.push_str("\\#")
            }
            '\n' => inspected.push_str("\\n"),
            '\r' => inspected.push_str("\\r"),
            '\t' => inspected.push_str("\\t"),
            '\u{c}' => inspected.push_str("\\f"),
            '\u{b}' => inspected.push_str("\\v"),
            '\u{8}' => inspected.push_str("\\b"),
            '\u{7}' => inspected.push_str("\\a"),
            '\u{1b}' => inspected.push_str("\\e"),
            ' '..='~' => inspected.push(character),
            _ if is_printable(character) => inspected.push(character),
            _ if (character as u32) < 0x10000 => {
                inspected.push_str(&format!("\\u{:04X}", character as u32))
            }
            _ => inspected.push_str(&format!("\\u{{{:X}}}", character as u32)),
        }
    }
    inspected.push('"');
    inspected
}

/// `rb_enc_isprint` for a non-ASCII character in Ruby 3.3 (Onigmo's
/// Unicode 15.0 `Print` class).
fn is_printable(character: char) -> bool {
    let code_point = character as u32;
    PRINTABLE_RANGES
        .binary_search_by(|&(first, last)| {
            if last < code_point {
                std::cmp::Ordering::Less
            } else if first > code_point {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// The non-ASCII code points `String#inspect` keeps literal in Ruby 3.3,
/// as inclusive ranges.
#[rustfmt::skip]
const PRINTABLE_RANGES: &[(u32, u32)] = &[
    (0xA0, 0x377), (0x37A, 0x37F), (0x384, 0x38A), (0x38C, 0x38C), (0x38E, 0x3A1),
    (0x3A3, 0x52F), (0x531, 0x556), (0x559, 0x58A), (0x58D, 0x58F), (0x591, 0x5C7),
    (0x5D0, 0x5EA), (0x5EF, 0x5F4), (0x600, 0x70D), (0x70F, 0x74A), (0x74D, 0x7B1),
    (0x7C0, 0x7FA), (0x7FD, 0x82D), (0x830, 0x83E), (0x840, 0x85B), (0x85E, 0x85E),
    (0x860, 0x86A), (0x870, 0x88E), (0x890, 0x891), (0x898, 0x983), (0x985, 0x98C),
    (0x98F, 0x990), (0x993, 0x9A8), (0x9AA, 0x9B0), (0x9B2, 0x9B2), (0x9B6, 0x9B9),
    (0x9BC, 0x9C4), (0x9C7, 0x9C8), (0x9CB, 0x9CE), (0x9D7, 0x9D7), (0x9DC, 0x9DD),
    (0x9DF, 0x9E3), (0x9E6, 0x9FE), (0xA01, 0xA03), (0xA05, 0xA0A), (0xA0F, 0xA10),
    (0xA13, 0xA28), (0xA2A, 0xA30), (0xA32, 0xA33), (0xA35, 0xA36), (0xA38, 0xA39),
    (0xA3C, 0xA3C), (0xA3E, 0xA42), (0xA47, 0xA48), (0xA4B, 0xA4D), (0xA51, 0xA51),
    (0xA59, 0xA5C), (0xA5E, 0xA5E), (0xA66, 0xA76), (0xA81, 0xA83), (0xA85, 0xA8D),
    (0xA8F, 0xA91), (0xA93, 0xAA8), (0xAAA, 0xAB0), (0xAB2, 0xAB3), (0xAB5, 0xAB9),
    (0xABC, 0xAC5), (0xAC7, 0xAC9), (0xACB, 0xACD), (0xAD0, 0xAD0), (0xAE0, 0xAE3),
    (0xAE6, 0xAF1), (0xAF9, 0xAFF), (0xB01, 0xB03), (0xB05, 0xB0C), (0xB0F, 0xB10),
    (0xB13, 0xB28), (0xB2A, 0xB30), (0xB32, 0xB33), (0xB35, 0xB39), (0xB3C, 0xB44),
    (0xB47, 0xB48), (0xB4B, 0xB4D), (0xB55, 0xB57), (0xB5C, 0xB5D), (0xB5F, 0xB63),
    (0xB66, 0xB77), (0xB82, 0xB83), (0xB85, 0xB8A), (0xB8E, 0xB90), (0xB92, 0xB95),
    (0xB99, 0xB9A), (0xB9C, 0xB9C), (0xB9E, 0xB9F), (0xBA3, 0xBA4), (0xBA8, 0xBAA),
    (0xBAE, 0xBB9), (0xBBE, 0xBC2), (0xBC6, 0xBC8), (0xBCA, 0xBCD), (0xBD0, 0xBD0),
    (0xBD7, 0xBD7), (0xBE6, 0xBFA), (0xC00, 0xC0C), (0xC0E, 0xC10), (0xC12, 0xC28),
    (0xC2A, 0xC39), (0xC3C, 0xC44), (0xC46, 0xC48), (0xC4A, 0xC4D), (0xC55, 0xC56),
    (0xC58, 0xC5A), (0xC5D, 0xC5D), (0xC60, 0xC63), (0xC66, 0xC6F), (0xC77, 0xC8C),
    (0xC8E, 0xC90), (0xC92, 0xCA8), (0xCAA, 0xCB3), (0xCB5, 0xCB9), (0xCBC, 0xCC4),
    (0xCC6, 0xCC8), (0xCCA, 0xCCD), (0xCD5, 0xCD6), (0xCDD, 0xCDE), (0xCE0, 0xCE3),
    (0xCE6, 0xCEF), (0xCF1, 0xCF3), (0xD00, 0xD0C), (0xD0E, 0xD10), (0xD12, 0xD44),
    (0xD46, 0xD48), (0xD4A, 0xD4F), (0xD54, 0xD63), (0xD66, 0xD7F), (0xD81, 0xD83),
    (0xD85, 0xD96), (0xD9A, 0xDB1), (0xDB3, 0xDBB), (0xDBD, 0xDBD), (0xDC0, 0xDC6),
    (0xDCA, 0xDCA), (0xDCF, 0xDD4), (0xDD6, 0xDD6), (0xDD8, 0xDDF), (0xDE6, 0xDEF),
    (0xDF2, 0xDF4), (0xE01, 0xE3A), (0xE3F, 0xE5B), (0xE81, 0xE82), (0xE84, 0xE84),
    (0xE86, 0xE8A), (0xE8C, 0xEA3), (0xEA5, 0xEA5), (0xEA7, 0xEBD), (0xEC0, 0xEC4),
    (0xEC6, 0xEC6), (0xEC8, 0xECE), (0xED0, 0xED9), (0xEDC, 0xEDF), (0xF00, 0xF47),
    (0xF49, 0xF6C), (0xF71, 0xF97), (0xF99, 0xFBC), (0xFBE, 0xFCC), (0xFCE, 0xFDA),
    (0x1000, 0x10C5), (0x10C7, 0x10C7), (0x10CD, 0x10CD), (0x10D0, 0x1248), (0x124A, 0x124D),
    (0x1250, 0x1256), (0x1258, 0x1258), (0x125A, 0x125D), (0x1260, 0x1288), (0x128A, 0x128D),
    (0x1290, 0x12B0), (0x12B2, 0x12B5), (0x12B8, 0x12BE), (0x12C0, 0x12C0), (0x12C2, 0x12C5),
    (0x12C8, 0x12D6), (0x12D8, 0x1310), (0x1312, 0x1315), (0x1318, 0x135A), (0x135D, 0x137C),
    (0x1380, 0x1399), (0x13A0, 0x13F5), (0x13F8, 0x13FD), (0x1400, 0x169C), (0x16A0, 0x16F8),
    (0x1700, 0x1715), (0x171F, 0x1736), (0x1740, 0x1753), (0x1760, 0x176C), (0x176E, 0x1770),
    (0x1772, 0x1773), (0x1780, 0x17DD), (0x17E0, 0x17E9), (0x17F0, 0x17F9), (0x1800, 0x1819),
    (0x1820, 0x1878), (0x1880, 0x18AA), (0x18B0, 0x18F5), (0x1900, 0x191E), (0x1920, 0x192B),
    (0x1930, 0x193B), (0x1940, 0x1940), (0x1944, 0x196D), (0x1970, 0x1974), (0x1980, 0x19AB),
    (0x19B0, 0x19C9), (0x19D0, 0x19DA), (0x19DE, 0x1A1B), (0x1A1E, 0x1A5E), (0x1A60, 0x1A7C),
    (0x1A7F, 0x1A89), (0x1A90, 0x1A99), (0x1AA0, 0x1AAD), (0x1AB0, 0x1ACE), (0x1B00, 0x1B4C),
    (0x1B50, 0x1B7E), (0x1B80, 0x1BF3), (0x1BFC, 0x1C37), (0x1C3B, 0x1C49), (0x1C4D, 0x1C88),
    (0x1C90, 0x1CBA), (0x1CBD, 0x1CC7), (0x1CD0, 0x1CFA), (0x1D00, 0x1F15), (0x1F18, 0x1F1D),
    (0x1F20, 0x1F45), (0x1F48, 0x1F4D), (0x1F50, 0x1F57), (0x1F59, 0x1F59), (0x1F5B, 0x1F5B),
    (0x1F5D, 0x1F5D), (0x1F5F, 0x1F7D), (0x1F80, 0x1FB4), (0x1FB6, 0x1FC4), (0x1FC6, 0x1FD3),
    (0x1FD6, 0x1FDB), (0x1FDD, 0x1FEF), (0x1FF2, 0x1FF4), (0x1FF6, 0x1FFE), (0x2000, 0x2027),
    (0x202A, 0x2064), (0x2066, 0x2071), (0x2074, 0x208E), (0x2090, 0x209C), (0x20A0, 0x20C0),
    (0x20D0, 0x20F0), (0x2100, 0x218B), (0x2190, 0x2426), (0x2440, 0x244A), (0x2460, 0x2B73),
    (0x2B76, 0x2B95), (0x2B97, 0x2CF3), (0x2CF9, 0x2D25), (0x2D27, 0x2D27), (0x2D2D, 0x2D2D),
    (0x2D30, 0x2D67), (0x2D6F, 0x2D70), (0x2D7F, 0x2D96), (0x2DA0, 0x2DA6), (0x2DA8, 0x2DAE),
    (0x2DB0, 0x2DB6), (0x2DB8, 0x2DBE), (0x2DC0, 0x2DC6), (0x2DC8, 0x2DCE), (0x2DD0, 0x2DD6),
    (0x2DD8, 0x2DDE), (0x2DE0, 0x2E5D), (0x2E80, 0x2E99), (0x2E9B, 0x2EF3), (0x2F00, 0x2FD5),
    (0x2FF0, 0x2FFB), (0x3000, 0x303F), (0x3041, 0x3096), (0x3099, 0x30FF), (0x3105, 0x312F),
    (0x3131, 0x318E), (0x3190, 0x31E3), (0x31F0, 0x321E), (0x3220, 0xA48C), (0xA490, 0xA4C6),
    (0xA4D0, 0xA62B), (0xA640, 0xA6F7), (0xA700, 0xA7CA), (0xA7D0, 0xA7D1), (0xA7D3, 0xA7D3),
    (0xA7D5, 0xA7D9), (0xA7F2, 0xA82C), (0xA830, 0xA839), (0xA840, 0xA877), (0xA880, 0xA8C5),
    (0xA8CE, 0xA8D9), (0xA8E0, 0xA953), (0xA95F, 0xA97C), (0xA980, 0xA9CD), (0xA9CF, 0xA9D9),
    (0xA9DE, 0xA9FE), (0xAA00, 0xAA36), (0xAA40, 0xAA4D), (0xAA50, 0xAA59), (0xAA5C, 0xAAC2),
    (0xAADB, 0xAAF6), (0xAB01, 0xAB06), (0xAB09, 0xAB0E), (0xAB11, 0xAB16), (0xAB20, 0xAB26),
    (0xAB28, 0xAB2E), (0xAB30, 0xAB6B), (0xAB70, 0xABED), (0xABF0, 0xABF9), (0xAC00, 0xD7A3),
    (0xD7B0, 0xD7C6), (0xD7CB, 0xD7FB), (0xE000, 0xFA6D), (0xFA70, 0xFAD9), (0xFB00, 0xFB06),
    (0xFB13, 0xFB17), (0xFB1D, 0xFB36), (0xFB38, 0xFB3C), (0xFB3E, 0xFB3E), (0xFB40, 0xFB41),
    (0xFB43, 0xFB44), (0xFB46, 0xFBC2), (0xFBD3, 0xFD8F), (0xFD92, 0xFDC7), (0xFDCF, 0xFDCF),
    (0xFDF0, 0xFE19), (0xFE20, 0xFE52), (0xFE54, 0xFE66), (0xFE68, 0xFE6B), (0xFE70, 0xFE74),
    (0xFE76, 0xFEFC), (0xFEFF, 0xFEFF), (0xFF01, 0xFFBE), (0xFFC2, 0xFFC7), (0xFFCA, 0xFFCF),
    (0xFFD2, 0xFFD7), (0xFFDA, 0xFFDC), (0xFFE0, 0xFFE6), (0xFFE8, 0xFFEE), (0xFFF9, 0xFFFD),
    (0x10000, 0x1000B), (0x1000D, 0x10026), (0x10028, 0x1003A), (0x1003C, 0x1003D), (0x1003F, 0x1004D),
    (0x10050, 0x1005D), (0x10080, 0x100FA), (0x10100, 0x10102), (0x10107, 0x10133), (0x10137, 0x1018E),
    (0x10190, 0x1019C), (0x101A0, 0x101A0), (0x101D0, 0x101FD), (0x10280, 0x1029C), (0x102A0, 0x102D0),
    (0x102E0, 0x102FB), (0x10300, 0x10323), (0x1032D, 0x1034A), (0x10350, 0x1037A), (0x10380, 0x1039D),
    (0x1039F, 0x103C3), (0x103C8, 0x103D5), (0x10400, 0x1049D), (0x104A0, 0x104A9), (0x104B0, 0x104D3),
    (0x104D8, 0x104FB), (0x10500, 0x10527), (0x10530, 0x10563), (0x1056F, 0x1057A), (0x1057C, 0x1058A),
    (0x1058C, 0x10592), (0x10594, 0x10595), (0x10597, 0x105A1), (0x105A3, 0x105B1), (0x105B3, 0x105B9),
    (0x105BB, 0x105BC), (0x10600, 0x10736), (0x10740, 0x10755), (0x10760, 0x10767), (0x10780, 0x10785),
    (0x10787, 0x107B0), (0x107B2, 0x107BA), (0x10800, 0x10805), (0x10808, 0x10808), (0x1080A, 0x10835),
    (0x10837, 0x10838), (0x1083C, 0x1083C), (0x1083F, 0x10855), (0x10857, 0x1089E), (0x108A7, 0x108AF),
    (0x108E0, 0x108F2), (0x108F4, 0x108F5), (0x108FB, 0x1091B), (0x1091F, 0x10939), (0x1093F, 0x1093F),
    (0x10980, 0x109B7), (0x109BC, 0x109CF), (0x109D2, 0x10A03), (0x10A05, 0x10A06), (0x10A0C, 0x10A13),
    (0x10A15, 0x10A17), (0x10A19, 0x10A35), (0x10A38, 0x10A3A), (0x10A3F, 0x10A48), (0x10A50, 0x10A58),
    (0x10A60, 0x10A9F), (0x10AC0, 0x10AE6), (0x10AEB, 0x10AF6), (0x10B00, 0x10B35), (0x10B39, 0x10B55),
    (0x10B58, 0x10B72), (0x10B78, 0x10B91), (0x10B99, 0x10B9C), (0x10BA9, 0x10BAF), (0x10C00, 0x10C48),
    (0x10C80, 0x10CB2), (0x10CC0, 0x10CF2), (0x10CFA, 0x10D27), (0x10D30, 0x10D39), (0x10E60, 0x10E7E),
    (0x10E80, 0x10EA9), (0x10EAB, 0x10EAD), (0x10EB0, 0x10EB1), (0x10EFD, 0x10F27), (0x10F30, 0x10F59),
    (0x10F70, 0x10F89), (0x10FB0, 0x10FCB), (0x10FE0, 0x10FF6), (0x11000, 0x1104D), (0x11052, 0x11075),
    (0x1107F, 0x110C2), (0x110CD, 0x110CD), (0x110D0, 0x110E8), (0x110F0, 0x110F9), (0x11100, 0x11134),
    (0x11136, 0x11147), (0x11150, 0x11176), (0x11180, 0x111DF), (0x111E1, 0x111F4), (0x11200, 0x11211),
    (0x11213, 0x11241), (0x11280, 0x11286), (0x11288, 0x11288), (0x1128A, 0x1128D), (0x1128F, 0x1129D),
    (0x1129F, 0x112A9), (0x112B0, 0x112EA), (0x112F0, 0x112F9), (0x11300, 0x11303), (0x11305, 0x1130C),
    (0x1130F, 0x11310), (0x11313, 0x11328), (0x1132A, 0x11330), (0x11332, 0x11333), (0x11335, 0x11339),
    (0x1133B, 0x11344), (0x11347, 0x11348), (0x1134B, 0x1134D), (0x11350, 0x11350), (0x11357, 0x11357),
    (0x1135D, 0x11363), (0x11366, 0x1136C), (0x11370, 0x11374), (0x11400, 0x1145B), (0x1145D, 0x11461),
    (0x11480, 0x114C7), (0x114D0, 0x114D9), (0x11580, 0x115B5), (0x115B8, 0x115DD), (0x11600, 0x11644),
    (0x11650, 0x11659), (0x11660, 0x1166C), (0x11680, 0x116B9), (0x116C0, 0x116C9), (0x11700, 0x1171A),
    (0x1171D, 0x1172B), (0x11730, 0x11746), (0x11800, 0x1183B), (0x118A0, 0x118F2), (0x118FF, 0x11906),
    (0x11909, 0x11909), (0x1190C, 0x11913), (0x11915, 0x11916), (0x11918, 0x11935), (0x11937, 0x11938),
    (0x1193B, 0x11946), (0x11950, 0x11959), (0x119A0, 0x119A7), (0x119AA, 0x119D7), (0x119DA, 0x119E4),
    (0x11A00, 0x11A47), (0x11A50, 0x11AA2), (0x11AB0, 0x11AF8), (0x11B00, 0x11B09), (0x11C00, 0x11C08),
    (0x11C0A, 0x11C36), (0x11C38, 0x11C45), (0x11C50, 0x11C6C), (0x11C70, 0x11C8F), (0x11C92, 0x11CA7),
    (0x11CA9, 0x11CB6), (0x11D00, 0x11D06), (0x11D08, 0x11D09), (0x11D0B, 0x11D36), (0x11D3A, 0x11D3A),
    (0x11D3C, 0x11D3D), (0x11D3F, 0x11D47), (0x11D50, 0x11D59), (0x11D60, 0x11D65), (0x11D67, 0x11D68),
    (0x11D6A, 0x11D8E), (0x11D90, 0x11D91), (0x11D93, 0x11D98), (0x11DA0, 0x11DA9), (0x11EE0, 0x11EF8),
    (0x11F00, 0x11F10), (0x11F12, 0x11F3A), (0x11F3E, 0x11F59), (0x11FB0, 0x11FB0), (0x11FC0, 0x11FF1),
    (0x11FFF, 0x12399), (0x12400, 0x1246E), (0x12470, 0x12474), (0x12480, 0x12543), (0x12F90, 0x12FF2),
    (0x13000, 0x13455), (0x14400, 0x14646), (0x16800, 0x16A38), (0x16A40, 0x16A5E), (0x16A60, 0x16A69),
    (0x16A6E, 0x16ABE), (0x16AC0, 0x16AC9), (0x16AD0, 0x16AED), (0x16AF0, 0x16AF5), (0x16B00, 0x16B45),
    (0x16B50, 0x16B59), (0x16B5B, 0x16B61), (0x16B63, 0x16B77), (0x16B7D, 0x16B8F), (0x16E40, 0x16E9A),
    (0x16F00, 0x16F4A), (0x16F4F, 0x16F87), (0x16F8F, 0x16F9F), (0x16FE0, 0x16FE4), (0x16FF0, 0x16FF1),
    (0x17000, 0x187F7), (0x18800, 0x18CD5), (0x18D00, 0x18D08), (0x1AFF0, 0x1AFF3), (0x1AFF5, 0x1AFFB),
    (0x1AFFD, 0x1AFFE), (0x1B000, 0x1B122), (0x1B132, 0x1B132), (0x1B150, 0x1B152), (0x1B155, 0x1B155),
    (0x1B164, 0x1B167), (0x1B170, 0x1B2FB), (0x1BC00, 0x1BC6A), (0x1BC70, 0x1BC7C), (0x1BC80, 0x1BC88),
    (0x1BC90, 0x1BC99), (0x1BC9C, 0x1BCA3), (0x1CF00, 0x1CF2D), (0x1CF30, 0x1CF46), (0x1CF50, 0x1CFC3),
    (0x1D000, 0x1D0F5), (0x1D100, 0x1D126), (0x1D129, 0x1D1EA), (0x1D200, 0x1D245), (0x1D2C0, 0x1D2D3),
    (0x1D2E0, 0x1D2F3), (0x1D300, 0x1D356), (0x1D360, 0x1D378), (0x1D400, 0x1D454), (0x1D456, 0x1D49C),
    (0x1D49E, 0x1D49F), (0x1D4A2, 0x1D4A2), (0x1D4A5, 0x1D4A6), (0x1D4A9, 0x1D4AC), (0x1D4AE, 0x1D4B9),
    (0x1D4BB, 0x1D4BB), (0x1D4BD, 0x1D4C3), (0x1D4C5, 0x1D505), (0x1D507, 0x1D50A), (0x1D50D, 0x1D514),
    (0x1D516, 0x1D51C), (0x1D51E, 0x1D539), (0x1D53B, 0x1D53E), (0x1D540, 0x1D544), (0x1D546, 0x1D546),
    (0x1D54A, 0x1D550), (0x1D552, 0x1D6A5), (0x1D6A8, 0x1D7CB), (0x1D7CE, 0x1DA8B), (0x1DA9B, 0x1DA9F),
    (0x1DAA1, 0x1DAAF), (0x1DF00, 0x1DF1E), (0x1DF25, 0x1DF2A), (0x1E000, 0x1E006), (0x1E008, 0x1E018),
    (0x1E01B, 0x1E021), (0x1E023, 0x1E024), (0x1E026, 0x1E02A), (0x1E030, 0x1E06D), (0x1E08F, 0x1E08F),
    (0x1E100, 0x1E12C), (0x1E130, 0x1E13D), (0x1E140, 0x1E149), (0x1E14E, 0x1E14F), (0x1E290, 0x1E2AE),
    (0x1E2C0, 0x1E2F9), (0x1E2FF, 0x1E2FF), (0x1E4D0, 0x1E4F9), (0x1E7E0, 0x1E7E6), (0x1E7E8, 0x1E7EB),
    (0x1E7ED, 0x1E7EE), (0x1E7F0, 0x1E7FE), (0x1E800, 0x1E8C4), (0x1E8C7, 0x1E8D6), (0x1E900, 0x1E94B),
    (0x1E950, 0x1E959), (0x1E95E, 0x1E95F), (0x1EC71, 0x1ECB4), (0x1ED01, 0x1ED3D), (0x1EE00, 0x1EE03),
    (0x1EE05, 0x1EE1F), (0x1EE21, 0x1EE22), (0x1EE24, 0x1EE24), (0x1EE27, 0x1EE27), (0x1EE29, 0x1EE32),
    (0x1EE34, 0x1EE37), (0x1EE39, 0x1EE39), (0x1EE3B, 0x1EE3B), (0x1EE42, 0x1EE42), (0x1EE47, 0x1EE47),
    (0x1EE49, 0x1EE49), (0x1EE4B, 0x1EE4B), (0x1EE4D, 0x1EE4F), (0x1EE51, 0x1EE52), (0x1EE54, 0x1EE54),
    (0x1EE57, 0x1EE57), (0x1EE59, 0x1EE59), (0x1EE5B, 0x1EE5B), (0x1EE5D, 0x1EE5D), (0x1EE5F, 0x1EE5F),
    (0x1EE61, 0x1EE62), (0x1EE64, 0x1EE64), (0x1EE67, 0x1EE6A), (0x1EE6C, 0x1EE72), (0x1EE74, 0x1EE77),
    (0x1EE79, 0x1EE7C), (0x1EE7E, 0x1EE7E), (0x1EE80, 0x1EE89), (0x1EE8B, 0x1EE9B), (0x1EEA1, 0x1EEA3),
    (0x1EEA5, 0x1EEA9), (0x1EEAB, 0x1EEBB), (0x1EEF0, 0x1EEF1), (0x1F000, 0x1F02B), (0x1F030, 0x1F093),
    (0x1F0A0, 0x1F0AE), (0x1F0B1, 0x1F0BF), (0x1F0C1, 0x1F0CF), (0x1F0D1, 0x1F0F5), (0x1F100, 0x1F1AD),
    (0x1F1E6, 0x1F202), (0x1F210, 0x1F23B), (0x1F240, 0x1F248), (0x1F250, 0x1F251), (0x1F260, 0x1F265),
    (0x1F300, 0x1F6D7), (0x1F6DC, 0x1F6EC), (0x1F6F0, 0x1F6FC), (0x1F700, 0x1F776), (0x1F77B, 0x1F7D9),
    (0x1F7E0, 0x1F7EB), (0x1F7F0, 0x1F7F0), (0x1F800, 0x1F80B), (0x1F810, 0x1F847), (0x1F850, 0x1F859),
    (0x1F860, 0x1F887), (0x1F890, 0x1F8AD), (0x1F8B0, 0x1F8B1), (0x1F900, 0x1FA53), (0x1FA60, 0x1FA6D),
    (0x1FA70, 0x1FA7C), (0x1FA80, 0x1FA88), (0x1FA90, 0x1FABD), (0x1FABF, 0x1FAC5), (0x1FACE, 0x1FADB),
    (0x1FAE0, 0x1FAE8), (0x1FAF0, 0x1FAF8), (0x1FB00, 0x1FB92), (0x1FB94, 0x1FBCA), (0x1FBF0, 0x1FBF9),
    (0x20000, 0x2A6DF), (0x2A700, 0x2B739), (0x2B740, 0x2B81D), (0x2B820, 0x2CEA1), (0x2CEB0, 0x2EBE0),
    (0x2F800, 0x2FA1D), (0x30000, 0x3134A), (0x31350, 0x323AF), (0xE0001, 0xE0001), (0xE0020, 0xE007F),
    (0xE0100, 0xE01EF), (0xF0000, 0xFFFFD), (0x100000, 0x10FFFD),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn message(source: &[u8]) -> String {
        let error = parse(source).unwrap_err();
        String::from_utf8_lossy(&error.message).into_owned()
    }

    fn float(source: &str) -> f64 {
        match parse(source.as_bytes()) {
            Ok(JsonValue::Float(value)) => value,
            other => panic!("{source}: {other:?}"),
        }
    }

    #[test]
    fn parses_values() {
        let value =
            parse(br#"{"a": [1, -2.5, "x\u00e9\ud83d\ude00\n", true, false, null], "b": {}}"#)
                .unwrap();
        assert_eq!(
            value,
            JsonValue::Hash(vec![
                (
                    b"a".to_vec(),
                    JsonValue::Array(vec![
                        JsonValue::Integer(1),
                        JsonValue::Float(-2.5),
                        JsonValue::String("xé😀\n".as_bytes().to_vec()),
                        JsonValue::Bool(true),
                        JsonValue::Bool(false),
                        JsonValue::Nil,
                    ])
                ),
                (b"b".to_vec(), JsonValue::Hash(Vec::new())),
            ])
        );
    }

    #[test]
    fn integers_of_any_size() {
        assert_eq!(parse(b"-0").unwrap(), JsonValue::Integer(0));
        assert_eq!(
            parse(b"-9223372036854775808").unwrap(),
            JsonValue::Integer(i64::MIN)
        );
        assert_eq!(
            parse(b"18446744073709551615").unwrap(),
            JsonValue::BigInteger("18446744073709551615".into())
        );
        assert_eq!(
            parse(b"-99999999999999999999").unwrap(),
            JsonValue::BigInteger("-99999999999999999999".into())
        );
    }

    #[test]
    fn floats_round_like_ruby() {
        assert_eq!(float("-0.0").to_bits(), (-0.0f64).to_bits());
        assert_eq!(float("1e400"), f64::INFINITY);
        assert_eq!(float("-1e-400").to_bits(), (-0.0f64).to_bits());
        assert_eq!(float("0e2147483647"), f64::INFINITY);
        assert_eq!(float("0.0e2147483647"), 0.0);
        assert_eq!(float("9007199254740993.0"), 9007199254740992.0);
        assert_eq!(float("2.4e-324"), 0.0);
        assert_eq!(float("2.5e-324"), 5e-324);
        assert_eq!(
            float(&format!("1{}e-25000", "0".repeat(25000))),
            f64::INFINITY
        );
        // Halfway between 1e-05 and the next float, in 66 significant
        // digits: a 67th fraction digit is ignored.
        let halfway = "0.0000100000000000000016650634863946134345269456389360129833221435546875";
        assert_eq!(float(halfway), 1e-05);
        assert_eq!(float(&format!("{halfway}1")), 1e-05);
        assert_eq!(
            float("1.000000000000000111022302462515654042363166809082031250000001"),
            1.0000000000000002
        );
    }

    #[test]
    fn messages_quote_the_source() {
        assert_eq!(message(b""), "unexpected end of input at line 1 column 1");
        assert_eq!(
            message(b"invalid"),
            "unexpected character: 'invalid' at line 1 column 1"
        );
        assert_eq!(
            message(b"[1,]"),
            "unexpected character: ']' at line 1 column 4"
        );
        assert_eq!(
            message(b"[1 2]"),
            "expected ',' or ']' after array value at line 1 column 4"
        );
        assert_eq!(
            message(b"{\"a\" 1}"),
            "expected ':' after object key at line 1 column 6"
        );
        assert_eq!(
            message(b"{\"a\":1 \"b\"}"),
            "expected ',' or '}' after object value, got: '\"b\"}' at line 1 column 8"
        );
        assert_eq!(
            message(b"{"),
            "expected object key, got EOF at line 1 column 2"
        );
        assert_eq!(
            message(b"{\"a\":1,}"),
            "expected object key, got: '}' at line 1 column 8"
        );
        assert_eq!(
            message(b"\"abc"),
            "unexpected end of input, expected closing \" at line 1 column 5"
        );
        assert_eq!(message(b"NaN"), "unexpected token 'NaN' at line 1 column 1");
        assert_eq!(
            message(b"-Infinity"),
            "invalid number: '-Infinity' at line 1 column 1"
        );
        assert_eq!(message(b"01"), "invalid number: '01' at line 1 column 1");
        assert_eq!(message(b"1."), "invalid number: '1.' at line 1 column 1");
        assert_eq!(
            message(b"// c\n1"),
            "unexpected token '//' at line 1 column 1"
        );
        assert_eq!(
            message(b"1 x"),
            "unexpected token at end of stream 'x' at line 1 column 3"
        );
        assert_eq!(
            message(b"\xef\xbb\xbf{}"),
            "unexpected character: '\u{feff}{}' at line 1 column 1"
        );
        assert_eq!(
            message(b"\x00"),
            "unexpected NULL byte:  at line 1 column 1"
        );
    }

    #[test]
    fn line_and_column_count_characters() {
        assert_eq!(
            message("{\n  \"é\": x}".as_bytes()),
            "unexpected character: 'x}' at line 2 column 8"
        );
        assert_eq!(
            message(b"\"\xff\" x"),
            "unexpected token at end of stream 'x' at line 1 column 5"
        );
    }

    #[test]
    fn long_tokens_are_cut_at_32_bytes() {
        assert_eq!(
            message("x".repeat(40).as_bytes()),
            format!(
                "unexpected character: '{}' at line 1 column 1",
                "x".repeat(32)
            )
        );
        let split = format!("[{}é", "x".repeat(31));
        assert_eq!(
            message(split.as_bytes()),
            format!(
                "unexpected character: '{}' at line 1 column 2",
                "x".repeat(31)
            )
        );
        let continuation = [b"1 ".as_slice(), &[0x80; 40]].concat();
        assert_eq!(
            message(&continuation),
            "unexpected token at end of stream '' at line 1 column 3"
        );
    }

    #[test]
    fn a_fragment_starting_at_whitespace_prints_the_rest_of_the_source() {
        assert_eq!(
            message(b"\"a\tb\" x\n y\x00z"),
            "invalid ASCII control character in string: \tb\" x\n y at line 1 column 3"
        );
    }

    #[test]
    fn escapes() {
        assert_eq!(
            message(br#""\x""#),
            r#"invalid escape character in string: '\x"' at line 1 column 2"#
        );
        assert_eq!(
            message(br#"["\u12"]"#),
            r#"incomplete unicode character escape sequence at '\u12"]' at line 1 column 3"#
        );
        assert_eq!(
            message(br#""ab\ud800cd""#),
            r#"incomplete surrogate pair at 'ab\ud800cd"' at line 1 column 2"#
        );
        assert_eq!(
            message(br#""a\nb\udc00""#),
            r#"unpaired trailing surrogate at 'b\udc00"' at line 1 column 5"#
        );
        assert_eq!(
            message(b"\"\\\n\""),
            "Invalid unescaped newline character (\\n) in string: '\\' at line 1 column 2"
        );
        assert_eq!(
            parse(br#""\/\"\\\b\f""#).unwrap(),
            JsonValue::String(b"/\"\\\x08\x0c".to_vec())
        );
        assert_eq!(parse(b"\"\xff\"").unwrap(), JsonValue::String(vec![0xff]));
    }

    #[test]
    fn duplicate_keys_raise_at_the_object() {
        assert_eq!(
            message(b"[1,\n {\"a\":1,\"b\":2,\"b\":3,\"a\":4}]"),
            "duplicate key \"b\" at line 2 column 2"
        );
        assert_eq!(
            message(br##"{"#{\u0001\u2028":1,"#{\u0001\u2028":2}"##),
            r#"duplicate key "\#{\u0001\u2028" at line 1 column 1"#
        );
        assert_eq!(
            message(b"{\"\xff\":1,\"\xff\":2}"),
            r#"duplicate key "\xFF" at line 1 column 1"#
        );
    }

    #[test]
    fn nesting_deeper_than_100_raises_nesting_error() {
        assert!(parse(format!("{}{}", "[".repeat(100), "]".repeat(100)).as_bytes()).is_ok());
        assert!(parse(format!("{}[]{}", "[".repeat(100), "]".repeat(100)).as_bytes()).is_ok());
        let error = parse("[".repeat(101).as_bytes()).unwrap_err();
        assert_eq!(error.class_name, "JSON::NestingError");
        assert_eq!(error.message, b"nesting of 101 is too deep");
        assert!(error.is_parser_error());
    }
}
