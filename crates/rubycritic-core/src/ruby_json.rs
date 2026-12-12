//! `JSON.dump` from the json gem 3.2.0 (the version in RubyCritic's
//! `Gemfile.lock`), for the values RubyCritic's JSON report holds.

/// A JSON value. Objects keep their keys in insertion order, as Ruby's
/// Hashes do.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// `JSON.dump(value)`: no spaces, `NaN` and `Infinity` allowed (written
    /// as `Float#to_s` writes them), only `"`, `\` and control characters
    /// escaped.
    pub fn dump(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Json::Integer(value) => out.push_str(&value.to_string()),
            Json::Float(value) => out.push_str(&float_to_json(*value)),
            Json::String(value) => write_string(value, out),
            Json::Array(values) => {
                out.push('[');
                for (index, value) in values.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    value.write(out);
                }
                out.push(']');
            }
            Json::Object(pairs) => {
                out.push('{');
                for (index, (key, value)) in pairs.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    write_string(key, out);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

impl From<&str> for Json {
    fn from(value: &str) -> Self {
        Json::String(value.to_string())
    }
}

impl From<String> for Json {
    fn from(value: String) -> Self {
        Json::String(value)
    }
}

impl<T: Into<Json>> From<Option<T>> for Json {
    fn from(value: Option<T>) -> Self {
        value.map_or(Json::Null, Into::into)
    }
}

impl From<i64> for Json {
    fn from(value: i64) -> Self {
        Json::Integer(value)
    }
}

impl From<f64> for Json {
    fn from(value: f64) -> Self {
        Json::Float(value)
    }
}

/// The generator's string escaping without `script_safe` or `ascii_only`.
fn write_string(value: &str, out: &mut String) {
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// `generate_json_float`: `Float#to_s` for NaN and the infinities,
/// otherwise `fpconv_dtoa`.
pub fn float_to_json(value: f64) -> String {
    if !value.is_finite() {
        return crate::ruby_float::float_to_s(value);
    }
    fpconv_dtoa(value)
}

// `fpconv_dtoa` from the gem's `ext/json/ext/vendor/fpconv.c` (from
// https://github.com/night-shift/fpconv, Boost Software License 1.0): Grisu2
// digits, which are usually but not always the shortest that round-trip.

#[derive(Clone, Copy)]
struct Fp {
    frac: u64,
    exp: i32,
}

const NPOWERS: i32 = 87;
const STEPPOWERS: i32 = 8;
const FIRSTPOWER: i32 = -348;
const EXPMAX: i32 = -32;
const EXPMIN: i32 = -60;

const POWERS_TEN: [(u64, i32); 87] = [
    (18054884314459144840, -1220),
    (13451937075301367670, -1193),
    (10022474136428063862, -1166),
    (14934650266808366570, -1140),
    (11127181549972568877, -1113),
    (16580792590934885855, -1087),
    (12353653155963782858, -1060),
    (18408377700990114895, -1034),
    (13715310171984221708, -1007),
    (10218702384817765436, -980),
    (15227053142812498563, -954),
    (11345038669416679861, -927),
    (16905424996341287883, -901),
    (12595523146049147757, -874),
    (9384396036005875287, -847),
    (13983839803942852151, -821),
    (10418772551374772303, -794),
    (15525180923007089351, -768),
    (11567161174868858868, -741),
    (17236413322193710309, -715),
    (12842128665889583758, -688),
    (9568131466127621947, -661),
    (14257626930069360058, -635),
    (10622759856335341974, -608),
    (15829145694278690180, -582),
    (11793632577567316726, -555),
    (17573882009934360870, -529),
    (13093562431584567480, -502),
    (9755464219737475723, -475),
    (14536774485912137811, -449),
    (10830740992659433045, -422),
    (16139061738043178685, -396),
    (12024538023802026127, -369),
    (17917957937422433684, -343),
    (13349918974505688015, -316),
    (9946464728195732843, -289),
    (14821387422376473014, -263),
    (11042794154864902060, -236),
    (16455045573212060422, -210),
    (12259964326927110867, -183),
    (18268770466636286478, -157),
    (13611294676837538539, -130),
    (10141204801825835212, -103),
    (15111572745182864684, -77),
    (11258999068426240000, -50),
    (16777216000000000000, -24),
    (12500000000000000000, 3),
    (9313225746154785156, 30),
    (13877787807814456755, 56),
    (10339757656912845936, 83),
    (15407439555097886824, 109),
    (11479437019748901445, 136),
    (17105694144590052135, 162),
    (12744735289059618216, 189),
    (9495567745759798747, 216),
    (14149498560666738074, 242),
    (10542197943230523224, 269),
    (15709099088952724970, 295),
    (11704190886730495818, 322),
    (17440603504673385349, 348),
    (12994262207056124023, 375),
    (9681479787123295682, 402),
    (14426529090290212157, 428),
    (10748601772107342003, 455),
    (16016664761464807395, 481),
    (11933345169920330789, 508),
    (17782069995880619868, 534),
    (13248674568444952270, 561),
    (9871031767461413346, 588),
    (14708983551653345445, 614),
    (10959046745042015199, 641),
    (16330252207878254650, 667),
    (12166986024289022870, 694),
    (18130221999122236476, 720),
    (13508068024458167312, 747),
    (10064294952495520794, 774),
    (14996968138956309548, 800),
    (11173611982879273257, 827),
    (16649979327439178909, 853),
    (12405201291620119593, 880),
    (9242595204427927429, 907),
    (13772540099066387757, 933),
    (10261342003245940623, 960),
    (15290591125556738113, 986),
    (11392378155556871081, 1013),
    (16975966327722178521, 1039),
    (12648080533535911531, 1066),
];

const FRACMASK: u64 = 0x000F_FFFF_FFFF_FFFF;
const EXPMASK: u64 = 0x7FF0_0000_0000_0000;
const HIDDENBIT: u64 = 0x0010_0000_0000_0000;
const SIGNMASK: u64 = 0x8000_0000_0000_0000;
const EXPBIAS: i32 = 1023 + 52;

const TENS: [u64; 20] = [
    10000000000000000000,
    1000000000000000000,
    100000000000000000,
    10000000000000000,
    1000000000000000,
    100000000000000,
    10000000000000,
    1000000000000,
    100000000000,
    10000000000,
    1000000000,
    100000000,
    10000000,
    1000000,
    100000,
    10000,
    1000,
    100,
    10,
    1,
];

fn find_cachedpow10(exp: i32) -> (Fp, i32) {
    const ONE_LOG_TEN: f64 = 0.30102999566398114;
    let approx = (-f64::from(exp + NPOWERS) * ONE_LOG_TEN) as i32;
    let mut idx = (approx - FIRSTPOWER) / STEPPOWERS;
    loop {
        let current = exp + POWERS_TEN[idx as usize].1 + 64;
        if current < EXPMIN {
            idx += 1;
            continue;
        }
        if current > EXPMAX {
            idx -= 1;
            continue;
        }
        let (frac, exp) = POWERS_TEN[idx as usize];
        return (Fp { frac, exp }, FIRSTPOWER + idx * STEPPOWERS);
    }
}

fn build_fp(d: f64) -> Fp {
    let bits = d.to_bits();
    let mut fp = Fp {
        frac: bits & FRACMASK,
        exp: ((bits & EXPMASK) >> 52) as i32,
    };
    if fp.exp != 0 {
        fp.frac += HIDDENBIT;
        fp.exp -= EXPBIAS;
    } else {
        fp.exp = -EXPBIAS + 1;
    }
    fp
}

fn normalize(fp: &mut Fp) {
    while fp.frac & HIDDENBIT == 0 {
        fp.frac <<= 1;
        fp.exp -= 1;
    }
    let shift = 64 - 52 - 1;
    fp.frac <<= shift;
    fp.exp -= shift;
}

fn get_normalized_boundaries(fp: &Fp) -> (Fp, Fp) {
    let mut upper = Fp {
        frac: (fp.frac << 1) + 1,
        exp: fp.exp - 1,
    };
    while upper.frac & (HIDDENBIT << 1) == 0 {
        upper.frac <<= 1;
        upper.exp -= 1;
    }
    let u_shift = 64 - 52 - 2;
    upper.frac <<= u_shift;
    upper.exp -= u_shift;

    let l_shift = if fp.frac == HIDDENBIT { 2 } else { 1 };
    let mut lower = Fp {
        frac: (fp.frac << l_shift) - 1,
        exp: fp.exp - l_shift,
    };
    lower.frac <<= lower.exp - upper.exp;
    lower.exp = upper.exp;
    (lower, upper)
}

fn multiply(a: &Fp, b: &Fp) -> Fp {
    const LOMASK: u64 = 0x0000_0000_FFFF_FFFF;
    let ah_bl = (a.frac >> 32) * (b.frac & LOMASK);
    let al_bh = (a.frac & LOMASK) * (b.frac >> 32);
    let al_bl = (a.frac & LOMASK) * (b.frac & LOMASK);
    let ah_bh = (a.frac >> 32) * (b.frac >> 32);
    let mut tmp = (ah_bl & LOMASK) + (al_bh & LOMASK) + (al_bl >> 32);
    tmp += 1u64 << 31;
    Fp {
        frac: ah_bh + (ah_bl >> 32) + (al_bh >> 32) + (tmp >> 32),
        exp: a.exp + b.exp + 64,
    }
}

fn round_digit(digits: &mut [u8], ndigits: usize, delta: u64, mut rem: u64, kappa: u64, frac: u64) {
    while rem < frac
        && delta - rem >= kappa
        && (rem.wrapping_add(kappa) < frac
            || frac - rem > rem.wrapping_add(kappa).wrapping_sub(frac))
    {
        digits[ndigits - 1] -= 1;
        rem += kappa;
    }
}

fn generate_digits(fp: &Fp, upper: &Fp, lower: &Fp, digits: &mut [u8; 18], k: &mut i32) -> usize {
    let wfrac = upper.frac - fp.frac;
    let mut delta = upper.frac - lower.frac;
    let one_exp = upper.exp;
    let one_frac = 1u64 << -one_exp;
    let mut part1 = upper.frac >> -one_exp;
    let mut part2 = upper.frac & (one_frac - 1);

    let mut idx = 0usize;
    let mut kappa = 10;
    let mut divp = 10;
    while kappa > 0 {
        let div = TENS[divp];
        let digit = part1 / div;
        if digit != 0 || idx != 0 {
            digits[idx] = digit as u8 + b'0';
            idx += 1;
        }
        part1 -= digit * div;
        kappa -= 1;
        let tmp = (part1 << -one_exp) + part2;
        if tmp <= delta {
            *k += kappa;
            round_digit(digits, idx, delta, tmp, div << -one_exp, wfrac);
            return idx;
        }
        divp += 1;
    }

    let mut unit = 18;
    loop {
        part2 = part2.wrapping_mul(10);
        delta = delta.wrapping_mul(10);
        kappa -= 1;
        let digit = part2 >> -one_exp;
        if digit != 0 || idx != 0 {
            digits[idx] = digit as u8 + b'0';
            idx += 1;
        }
        part2 &= one_frac - 1;
        if part2 < delta {
            *k += kappa;
            round_digit(
                digits,
                idx,
                delta,
                part2,
                one_frac,
                wfrac.wrapping_mul(TENS[unit]),
            );
            return idx;
        }
        unit -= 1;
    }
}

fn grisu2(d: f64, digits: &mut [u8; 18]) -> (usize, i32) {
    let mut w = build_fp(d);
    let (mut lower, mut upper) = get_normalized_boundaries(&w);
    normalize(&mut w);
    let (cp, k) = find_cachedpow10(upper.exp);
    w = multiply(&w, &cp);
    upper = multiply(&upper, &cp);
    lower = multiply(&lower, &cp);
    lower.frac += 1;
    upper.frac -= 1;
    let mut big_k = -k;
    let ndigits = generate_digits(&w, &upper, &lower, digits, &mut big_k);
    (ndigits, big_k)
}

fn emit_digits(digits: &[u8], mut ndigits: usize, k: i32, negative: bool, out: &mut String) {
    let push = |out: &mut String, bytes: &[u8]| {
        out.push_str(std::str::from_utf8(bytes).expect("ASCII digits"))
    };
    let mut exp = (k + ndigits as i32 - 1).abs();

    if k >= 0 && exp < 15 {
        push(out, &digits[..ndigits]);
        out.extend(std::iter::repeat_n('0', k as usize));
        out.push_str(".0");
        return;
    }

    if k < 0 && (k > -7 || exp < 10) {
        let offset = ndigits as i32 - k.abs();
        if offset <= 0 {
            out.push_str("0.");
            out.extend(std::iter::repeat_n('0', (-offset) as usize));
            push(out, &digits[..ndigits]);
        } else {
            let offset = offset as usize;
            push(out, &digits[..offset]);
            out.push('.');
            push(out, &digits[offset..ndigits]);
        }
        return;
    }

    ndigits = ndigits.min(18 - usize::from(negative));
    push(out, &digits[..1]);
    if ndigits > 1 {
        out.push('.');
        push(out, &digits[1..ndigits]);
    }
    out.push('e');
    out.push(if k + ndigits as i32 - 1 < 0 { '-' } else { '+' });
    let mut cent = 0;
    if exp > 99 {
        cent = exp / 100;
        out.push((b'0' + cent as u8) as char);
        exp -= cent * 100;
    }
    if exp > 9 {
        let dec = exp / 10;
        out.push((b'0' + dec as u8) as char);
        exp -= dec * 10;
    } else if cent != 0 {
        out.push('0');
    }
    out.push((b'0' + (exp % 10) as u8) as char);
}

/// `fpconv_dtoa` for a finite value.
fn fpconv_dtoa(d: f64) -> String {
    let mut out = String::new();
    let negative = d.to_bits() & SIGNMASK != 0;
    if negative {
        out.push('-');
    }
    if d == 0.0 {
        out.push_str("0.0");
        return out;
    }
    let mut digits = [0u8; 18];
    let (ndigits, k) = grisu2(d.abs(), &mut digits);
    emit_digits(&digits, ndigits, k, negative, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected text from `JSON.dump` with json 3.2.0.
    #[test]
    fn floats_follow_the_json_gem() {
        let cases: &[(f64, &str)] = &[
            (1e20, "1e+20"),
            (1e16, "1e+16"),
            (1e15, "1e+15"),
            (123456789012345680.0, "1.2345678901234568e+17"),
            (0.1, "0.1"),
            (100.0, "100.0"),
            (1e-5, "0.00001"),
            (0.0001, "0.0001"),
            (-0.0, "-0.0"),
            (f64::INFINITY, "Infinity"),
            (12.34, "12.34"),
            (85.5, "85.5"),
            (5e-324, "5e-324"),
            (1.7976931348623157e308, "1.7976931348623157e+308"),
            (1e-7, "0.0000001"),
            (123456.789e-10, "0.0000123456789"),
            (-2.5, "-2.5"),
        ];
        for &(value, expected) in cases {
            assert_eq!(float_to_json(value), expected, "{value:e}");
        }
    }

    #[test]
    fn strings_escape_like_the_json_gem() {
        let value = Json::String("\u{1}\u{1f}\u{7f}/é\u{2028}<>&\\\"\n".to_string());
        assert_eq!(
            value.dump(),
            "\"\\u0001\\u001f\u{7f}/é\u{2028}<>&\\\\\\\"\\n\""
        );
    }

    #[test]
    fn objects_keep_their_order() {
        let value = Json::Object(vec![
            ("b".to_string(), Json::Integer(1)),
            (
                "a".to_string(),
                Json::Array(vec![Json::Null, Json::Bool(true)]),
            ),
        ]);
        assert_eq!(value.dump(), "{\"b\":1,\"a\":[null,true]}");
    }
}

#[cfg(test)]
mod corpus {
    /// Compares with `JSON.dump` output in the file named by
    /// `RUBY_JSON_FLOATS` (lines of `bits text`), when set.
    #[test]
    fn floats_match_a_ruby_corpus() {
        let Ok(path) = std::env::var("RUBY_JSON_FLOATS") else {
            return;
        };
        let text = std::fs::read_to_string(path).unwrap();
        let mut mismatches = 0;
        for line in text.lines() {
            let (bits, expected) = line.split_once(' ').unwrap();
            let value = f64::from_bits(bits.parse().unwrap());
            let actual = super::float_to_json(value);
            if actual != expected {
                mismatches += 1;
                if mismatches < 10 {
                    eprintln!("{bits}: ours {actual}, json gem {expected}");
                }
            }
        }
        assert_eq!(mismatches, 0);
    }
}
