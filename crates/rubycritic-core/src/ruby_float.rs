//! Ruby's `Float` arithmetic and formatting where RubyCritic's numbers
//! depend on it.

pub use flog_core::ruby_format::float_to_s;

/// `Float#round(ndigits)` for `ndigits > 0`, ported from `rb_float_round`
/// in Ruby 3.3's `numeric.c` (`ROUND_HALF_UP`): not the decimal rounding of
/// the printed value, but `round(x * 10**n) / 10**n` with a correction
/// for products that `x * 10**n` rounded down.
pub fn round(number: f64, ndigits: i32) -> f64 {
    assert!(
        ndigits > 0 && ndigits <= 14,
        "ndigits {ndigits} is outside what RubyCritic uses"
    );
    if number == 0.0 || !number.is_finite() {
        return number;
    }
    let binexp = frexp_exponent(number);
    if float_round_overflow(ndigits, binexp) {
        return number;
    }
    if number > 0.0 && float_round_underflow(ndigits, binexp) {
        return 0.0;
    }
    let scale = 10f64.powi(ndigits);
    round_half_up(number, scale) / scale
}

/// The exponent `frexp` gives: `number = m * 2**exponent` with
/// `0.5 <= |m| < 1`.
fn frexp_exponent(number: f64) -> i32 {
    let bits = number.abs().to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    if exponent == 0 {
        // Subnormal: normalize first.
        return frexp_exponent(number * 2f64.powi(64)) - 64;
    }
    exponent - 1022
}

/// `float_round_overflow`: the number has no digits below `10**-ndigits`.
fn float_round_overflow(ndigits: i32, binexp: i32) -> bool {
    const FLOAT_DIG: i32 = f64::DIGITS as i32 + 2;
    ndigits
        >= FLOAT_DIG
            - if binexp > 0 {
                binexp / 4
            } else {
                binexp / 3 - 1
            }
}

/// `float_round_underflow`: the number rounds to zero.
fn float_round_underflow(ndigits: i32, binexp: i32) -> bool {
    ndigits
        < -(if binexp > 0 {
            binexp / 3 + 1
        } else {
            binexp / 4
        })
}

/// `round_half_up(x, s)`.
fn round_half_up(x: f64, s: f64) -> f64 {
    let mut f = (x * s).round();
    if x > 0.0 {
        if (f + 0.5) / s <= x {
            f += 1.0;
        }
    } else if (f - 0.5) / s >= x {
        f -= 1.0;
    }
    f
}

/// `Float#round` with no digits, as an integer (half away from zero).
pub fn round_to_integer(number: f64) -> i64 {
    number.round() as i64
}

/// `Array#sum` and `Enumerable#sum` once a Float is involved: the
/// Kahan-Babuska compensated sum of `values`, starting from `0.0`, with
/// Ruby's handling of infinities and NaN.
pub fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let (mut f, mut c) = (0.0_f64, 0.0_f64);
    for x in values {
        if f.is_nan() {
            continue;
        }
        if x.is_nan() {
            f = x;
            continue;
        }
        if x.is_infinite() {
            f = if f.is_infinite() && x.is_sign_negative() != f.is_sign_negative() {
                f64::NAN
            } else {
                x
            };
            continue;
        }
        if f.is_infinite() {
            continue;
        }
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x;
        } else {
            c += (x - t) + f;
        }
        f = t;
    }
    f + c
}

/// `format('%.Nf', number)`: Ruby's `BSD__dtoa` in mode 3. Like C's
/// printf it rounds correctly, except that Ruby's fast path, run in
/// floating point when at most 14 digits are wanted, treats a value within
/// its error bound of a tie as the tie and rounds it to the even digit
/// (`format('%.2f', 2.675)` is `"2.68"`, although 2.675 is stored as
/// 2.67499...).
pub fn format_fixed(number: f64, precision: usize) -> String {
    if number.is_nan() {
        return "NaN".to_string();
    }
    if number.is_infinite() {
        return if number < 0.0 { "-Inf" } else { "Inf" }.to_string();
    }
    let sign = if number.is_sign_negative() && number != 0.0 {
        "-"
    } else {
        ""
    };
    let magnitude = number.abs();
    if magnitude == 0.0 {
        return format!("{sign}{:.precision$}", 0.0);
    }
    let correctly_rounded = format!("{magnitude:.precision$}");
    let digits = match dtoa_fast_path(magnitude, precision as i32) {
        FastPath::Digits {
            digits,
            decimal_exponent,
        } => fixed_from_digits(&digits, decimal_exponent, precision),
        FastPath::NearTieWithEvenDigit {
            digits,
            decimal_exponent,
        } => fixed_from_digits(&digits, decimal_exponent, precision),
        FastPath::Failed => correctly_rounded,
    };
    format!("{sign}{digits}")
}

/// What the floating-point fast path of `BSD__dtoa` (mode 3) decided.
enum FastPath {
    /// The digits, and the decimal exponent of the first one.
    Digits {
        digits: Vec<u8>,
        decimal_exponent: i32,
    },
    /// The value is within the error bound of a tie and the last digit is
    /// even: the exact path then keeps these digits without rounding up
    /// (`half` is set).
    NearTieWithEvenDigit {
        digits: Vec<u8>,
        decimal_exponent: i32,
    },
    /// `fast_failed`: the exact path rounds correctly.
    Failed,
}

const TENS: [f64; 23] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];
const BIGTENS: [f64; 5] = [1e16, 1e32, 1e64, 1e128, 1e256];
/// `Quick_max` for IEEE doubles.
const QUICK_MAX: i32 = 14;
/// `Ten_pmax`.
const TEN_PMAX: i32 = 22;

/// The fast path of `BSD__dtoa(d, 3, ndigits)` for a positive, finite `d`.
fn dtoa_fast_path(d: f64, ndigits: i32) -> FastPath {
    let bits = d.to_bits();
    let biased_exponent = ((bits >> 52) & 0x7ff) as i32;
    if biased_exponent == 0 {
        return FastPath::Failed; // denormal: the exact path handles it
    }
    // `d2`: d with its exponent set to 0, in [1, 2); `i`: d's exponent.
    let d2 = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    let i = biased_exponent - 1023;
    // dtoa's own constants (the last is log10(2) rounded as dtoa writes it).
    #[allow(clippy::approx_constant)]
    let ds = (d2 - 1.5) * 0.289529654602168 + 0.1760912590558 + f64::from(i) * 0.301029995663981;
    let mut k = ds as i32;
    if ds < 0.0 && ds != f64::from(k) {
        k -= 1;
    }
    let mut k_check = true;
    if (0..=TEN_PMAX).contains(&k) {
        if d < TENS[k as usize] {
            k -= 1;
        }
        k_check = false;
    }
    let mut ilim = ndigits + k + 1;
    let ilim1 = ilim - 1;
    if !(0..=QUICK_MAX).contains(&ilim) {
        return FastPath::Failed;
    }

    let mut value = d;
    let mut ieps = 2.0;
    if k > 0 {
        let mut divisor = TENS[(k & 0xf) as usize];
        let mut j = k >> 4;
        if j & 0x10 != 0 {
            j &= 0x10 - 1;
            value /= BIGTENS[4];
            ieps += 1.0;
        }
        let mut index = 0;
        while j != 0 {
            if j & 1 != 0 {
                ieps += 1.0;
                divisor *= BIGTENS[index];
            }
            j >>= 1;
            index += 1;
        }
        value /= divisor;
    } else if k < 0 {
        let j1 = -k;
        value *= TENS[(j1 & 0xf) as usize];
        let mut j = j1 >> 4;
        let mut index = 0;
        while j != 0 {
            if j & 1 != 0 {
                ieps += 1.0;
                value *= BIGTENS[index];
            }
            j >>= 1;
            index += 1;
        }
    }
    if k_check && value < 1.0 && ilim > 0 {
        if ilim1 <= 0 {
            return FastPath::Failed;
        }
        ilim = ilim1;
        k -= 1;
        value *= 10.0;
        ieps += 1.0;
    }
    // `word0(eps) -= (P-1)*Exp_msk1`: eps divided by 2^52.
    let mut eps = (ieps * value + 7.0) * f64::powi(2.0, -52);
    if ilim == 0 {
        value -= 5.0;
        if value > eps {
            return FastPath::Digits {
                digits: vec![b'1'],
                decimal_exponent: k + 1,
            };
        }
        if value < -eps {
            return FastPath::Digits {
                digits: Vec::new(),
                decimal_exponent: k,
            };
        }
        return FastPath::Failed;
    }
    eps *= TENS[(ilim - 1) as usize];
    let mut digits = Vec::new();
    let mut digit_index = 1;
    loop {
        let whole = value as i64;
        value -= whole as f64;
        if value == 0.0 {
            ilim = digit_index;
        }
        digits.push(b'0' + whole as u8);
        if digit_index == ilim {
            if value > 0.5 + eps {
                return bump_up(digits, k);
            }
            if value < 0.5 - eps {
                while digits.last() == Some(&b'0') {
                    digits.pop();
                }
                return FastPath::Digits {
                    digits,
                    decimal_exponent: k,
                };
            }
            if (digits.last().expect("a digit") - b'0') & 1 == 1 {
                return bump_up(digits, k);
            }
            return FastPath::NearTieWithEvenDigit {
                digits,
                decimal_exponent: k,
            };
        }
        digit_index += 1;
        value *= 10.0;
    }
}

/// `bump_up`: adds one to the last digit, carrying through nines.
fn bump_up(mut digits: Vec<u8>, mut k: i32) -> FastPath {
    loop {
        match digits.pop() {
            Some(b'9') => continue,
            Some(digit) => {
                digits.push(digit + 1);
                break;
            }
            None => {
                k += 1;
                digits.push(b'1');
                break;
            }
        }
    }
    FastPath::Digits {
        digits,
        decimal_exponent: k,
    }
}

/// The `%f` text for significant `digits` whose first digit is at
/// 10^`decimal_exponent`, with `precision` digits after the point.
fn fixed_from_digits(digits: &[u8], decimal_exponent: i32, precision: usize) -> String {
    let point = decimal_exponent + 1; // digits before the decimal point
    let digit_at = |position: i32| -> u8 {
        if position >= 0 && (position as usize) < digits.len() {
            digits[position as usize]
        } else {
            b'0'
        }
    };
    let mut text = String::new();
    if point <= 0 {
        text.push('0');
    } else {
        for position in 0..point {
            text.push(digit_at(position) as char);
        }
    }
    if precision > 0 {
        text.push('.');
        for offset in 0..precision as i32 {
            text.push(digit_at(point + offset) as char);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected values from Ruby 3.3.
    #[test]
    fn round_follows_ruby() {
        let cases: &[(f64, i32, &str)] = &[
            (1.005, 2, "1.01"),
            (1.015, 2, "1.02"),
            (2.675, 2, "2.68"),
            (0.285, 2, "0.29"),
            (-1.005, 2, "-1.01"),
            (12.345, 1, "12.3"),
            (0.05, 1, "0.1"),
            (0.15, 1, "0.2"),
            (85.4999, 2, "85.5"),
            (1e-5, 2, "0.0"),
            (123456789.125, 2, "123456789.13"),
            (3.0, 2, "3.0"),
        ];
        for &(number, ndigits, expected) in cases {
            assert_eq!(
                float_to_s(round(number, ndigits)),
                expected,
                "{number}.round({ndigits})"
            );
        }
    }

    #[test]
    fn sum_compensates_like_ruby() {
        // [0.1, 0.2, 0.3].sum == 0.6 in Ruby; a plain fold gives 0.6000000000000001.
        assert_eq!(sum([0.1, 0.2, 0.3]), 0.6);
        assert_eq!(float_to_s(sum([3.0, 1e100, -1e100])), "3.0");
        assert!(sum([f64::INFINITY, f64::NEG_INFINITY]).is_nan());
        assert_eq!(sum([]), 0.0);
    }

    /// Expected values from Ruby 3.3's `format('%.2f', x)`.
    #[test]
    fn format_fixed_follows_ruby() {
        let cases: &[(f64, &str)] = &[
            (2.675, "2.68"),
            (1.005, "1.00"),
            (1.015, "1.02"),
            (0.285, "0.28"),
            (33.335, "33.34"),
            (99.995, "100.00"),
            (0.125, "0.12"),
            (0.375, "0.38"),
            (0.0, "0.00"),
            (100.0, "100.00"),
            (66.66666666666667, "66.67"),
            (0.004, "0.00"),
            (0.006, "0.01"),
            (0.005, "0.01"),
            (12.5, "12.50"),
            (85.71428571428571, "85.71"),
        ];
        for &(number, expected) in cases {
            assert_eq!(format_fixed(number, 2), expected, "{number}");
        }
    }
}
