//! `DidYouMean::SpellChecker` 1.6.3 (Ruby 3.3), which OptionParser uses to
//! suggest options in its `invalid option` messages.

use flog_core::ruby_sort::sort_by_numeric_keys;

/// `DidYouMean::SpellChecker.new(dictionary:).correct(input)`.
pub fn correct(dictionary: &[&str], input: &str) -> Vec<String> {
    let normalized_input = normalize(input);
    let input_length = normalized_input.chars().count();
    let threshold = if input_length > 3 { 0.834 } else { 0.77 };

    let mut words: Vec<&str> = dictionary
        .iter()
        .copied()
        .filter(|word| jaro_winkler_distance(&normalize(word), &normalized_input) >= threshold)
        .filter(|word| *word != input)
        .collect();
    // `sort_by!` on Float keys, then `reverse!`.
    let keys: Vec<f64> = words
        .iter()
        .map(|word| jaro_winkler_distance(word, &normalized_input))
        .collect();
    let order = sort_by_numeric_keys(&keys);
    words = order.into_iter().rev().map(|index| words[index]).collect();

    let threshold = (input_length as f64 * 0.25).ceil() as usize;
    let corrections: Vec<String> = words
        .iter()
        .filter(|word| levenshtein_distance(&normalize(word), &normalized_input) <= threshold)
        .map(|word| word.to_string())
        .collect();
    if !corrections.is_empty() {
        return corrections;
    }
    words
        .iter()
        .find(|word| {
            let word = normalize(word);
            let length = input_length.min(word.chars().count());
            levenshtein_distance(&word, &normalized_input) < length
        })
        .map(|word| vec![word.to_string()])
        .unwrap_or_default()
}

/// `DidYouMean::Formatter.message_for(corrections)`.
pub fn message_for(corrections: &[String]) -> String {
    if corrections.is_empty() {
        String::new()
    } else {
        format!("\nDid you mean?  {}", corrections.join("\n               "))
    }
}

/// `normalize`: downcased, without `@`.
fn normalize(word: &str) -> String {
    word.to_lowercase().replace('@', "")
}

/// `DidYouMean::Jaro.distance`.
fn jaro_distance(a: &str, b: &str) -> f64 {
    let (mut s1, mut s2): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if s1.len() > s2.len() {
        std::mem::swap(&mut s1, &mut s2);
    }
    let (length1, length2) = (s1.len(), s2.len());
    let range = (length2 / 2).saturating_sub(1);
    let mut flags1 = vec![false; length1];
    let mut flags2 = vec![false; length2 + range + 1];
    let mut m = 0.0;
    for i in 0..length1 {
        let last = i + range;
        let mut j = i.saturating_sub(range);
        while j <= last {
            if !flags2[j] && s2.get(j) == Some(&s1[i]) {
                flags2[j] = true;
                flags1[i] = true;
                m += 1.0;
                break;
            }
            j += 1;
        }
    }
    let mut t = 0.0;
    let mut k = 0;
    for i in 0..length1 {
        if flags1[i] {
            let mut j = k;
            let mut index = k;
            while j < length2 {
                index = j;
                if flags2[j] {
                    k = j + 1;
                    break;
                }
                j += 1;
            }
            if s2.get(index) != Some(&s1[i]) {
                t += 1.0;
            }
        }
    }
    let t: f64 = (t / 2.0_f64).floor();
    if m == 0.0 {
        0.0
    } else {
        (m / length1 as f64 + m / length2 as f64 + (m - t) / m) / 3.0
    }
}

/// `DidYouMean::JaroWinkler.distance`.
fn jaro_winkler_distance(a: &str, b: &str) -> f64 {
    const WEIGHT: f64 = 0.1;
    const THRESHOLD: f64 = 0.7;
    let jaro = jaro_distance(a, b);
    if jaro <= THRESHOLD {
        return jaro;
    }
    let b: Vec<char> = b.chars().collect();
    let mut prefix_bonus = 0;
    for (i, c) in a.chars().enumerate() {
        if b.get(i) == Some(&c) && i < 4 {
            prefix_bonus += 1;
        } else {
            break;
        }
    }
    jaro + (f64::from(prefix_bonus) * WEIGHT * (1.0 - jaro))
}

/// `DidYouMean::Levenshtein.distance`.
fn levenshtein_distance(a: &str, b: &str) -> usize {
    let s2: Vec<char> = b.chars().collect();
    let (n, m) = (a.chars().count(), s2.len());
    if n == 0 {
        return m;
    }
    if m == 0 {
        return n;
    }
    let mut d: Vec<usize> = (0..=m).collect();
    let mut x = 0;
    for (index, c1) in a.chars().enumerate() {
        let mut i = index + 1;
        for j in 0..m {
            let cost = usize::from(c1 != s2[j]);
            let (insertion, deletion, substitution) = (d[j + 1] + 1, i + 1, d[j] + cost);
            x = if insertion < deletion && insertion < substitution {
                insertion
            } else if deletion < substitution {
                deletion
            } else {
                substitution
            };
            d[j] = i;
            i = x;
        }
        d[m] = x;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: &[&str] = &[
        "path",
        "branch",
        "maximum-decrease",
        "format",
        "custom-format",
        "minimum-score",
        "churn-after",
        "mode-ci",
        "deduplicate-symlinks",
        "suppress-ratings",
        "no-browser",
        "coverage-path",
        "help",
        "*-completion-bash",
        "*-completion-zsh",
        "version",
        "",
    ];

    #[test]
    fn suggestions_match_ruby() {
        assert_eq!(correct(LONG, "brnch"), ["branch"]);
        assert_eq!(correct(LONG, "formt"), ["format"]);
        assert_eq!(correct(LONG, "no-brower"), ["no-browser"]);
        assert!(correct(LONG, "bogus").is_empty());
        assert!(correct(LONG, "x").is_empty());
        assert_eq!(
            message_for(&["branch".to_string()]),
            "\nDid you mean?  branch"
        );
    }
}
