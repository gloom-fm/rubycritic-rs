//! Ruby's `File` and `Pathname` path functions that RubyCritic's results
//! depend on, ported from `dir.c` and `file.c` for POSIX systems.

/// `File.fnmatch?(pattern, path, flags)` with `flags` made of
/// `File::FNM_PATHNAME` (`pathname`) and `File::FNM_EXTGLOB` (`extglob`).
/// Escapes are on, `FNM_DOTMATCH` and `FNM_CASEFOLD` are off: a leading `.`
/// (with `pathname`, also one after a `/`) only matches a literal `.`.
/// Without `extglob` braces are literal; with it, the path matches when it
/// matches one of the patterns the braces expand to.
pub fn fnmatch(pattern: &str, path: &str, pathname: bool, extglob: bool) -> bool {
    if extglob {
        brace_expand(pattern)
            .iter()
            .any(|expanded| fnmatch_without_braces(expanded, path, pathname))
    } else {
        fnmatch_without_braces(pattern, path, pathname)
    }
}

/// `fnmatch` with braces literal.
fn fnmatch_without_braces(pattern: &str, path: &str, pathname: bool) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let path: Vec<char> = path.chars().collect();
    if pathname {
        fnmatch_pathname(&pattern, &path)
    } else {
        let (mut p, mut s) = (0, 0);
        fnmatch_helper(&pattern, &path, &mut p, &mut s, false)
    }
}

/// `fnmatch` with `FNM_PATHNAME`: each `/`-separated segment is matched on
/// its own, and `**/` matches any number of directories that do not start
/// with a `.`.
fn fnmatch_pathname(pattern: &[char], path: &[char]) -> bool {
    let (mut p, mut s) = (0, 0);
    let (mut ptmp, mut stmp): (Option<usize>, Option<usize>) = (None, None);
    loop {
        if pattern[p..].starts_with(&['*', '*', '/']) {
            while pattern[p..].starts_with(&['*', '*', '/']) {
                p += 3;
            }
            ptmp = Some(p);
            stmp = Some(s);
        }
        if fnmatch_helper(pattern, path, &mut p, &mut s, true) {
            while s < path.len() && path[s] != '/' {
                s += 1;
            }
            if p < pattern.len() && s < path.len() {
                p += 1;
                s += 1;
                continue;
            }
            if p >= pattern.len() && s >= path.len() {
                return true;
            }
        }
        // Try the `**/` one directory further down.
        if let (Some(retry_p), Some(mut retry_s)) = (ptmp, stmp) {
            if path.get(retry_s) != Some(&'.') {
                while retry_s < path.len() && path[retry_s] != '/' {
                    retry_s += 1;
                }
                if retry_s < path.len() {
                    retry_s += 1;
                    p = retry_p;
                    s = retry_s;
                    stmp = Some(retry_s);
                    continue;
                }
            }
        }
        return false;
    }
}

/// `fnmatch_helper`: matches one segment (with `pathname`) or the whole
/// string, leaving `p` and `s` where matching stopped.
fn fnmatch_helper(
    pattern: &[char],
    path: &[char],
    p: &mut usize,
    s: &mut usize,
    pathname: bool,
) -> bool {
    let is_end = |chars: &[char], index: usize| match chars.get(index) {
        None => true,
        Some('/') => pathname,
        Some(_) => false,
    };
    let unescape = |index: usize| {
        if pattern.get(index) == Some(&'\\') {
            index + 1
        } else {
            index
        }
    };
    let (mut pi, mut si) = (*p, *s);
    let (mut ptmp, mut stmp): (Option<usize>, Option<usize>) = (None, None);
    macro_rules! finish {
        ($matched:expr) => {{
            *p = pi;
            *s = si;
            return $matched;
        }};
    }

    // A leading period only matches a literal period.
    if path.get(si) == Some(&'.') && pattern.get(unescape(pi)) != Some(&'.') {
        finish!(false);
    }
    loop {
        match pattern.get(pi) {
            Some('*') => {
                while pattern.get(pi) == Some(&'*') {
                    pi += 1;
                }
                if is_end(pattern, unescape(pi)) {
                    pi = unescape(pi);
                    finish!(true);
                }
                if is_end(path, si) {
                    finish!(false);
                }
                ptmp = Some(pi);
                stmp = Some(si);
                continue;
            }
            Some('?') => {
                if is_end(path, si) {
                    finish!(false);
                }
                pi += 1;
                si += 1;
                continue;
            }
            Some('[') => {
                if is_end(path, si) {
                    finish!(false);
                }
                if let Some(after) = bracket(pattern, pi + 1, path[si]) {
                    pi = after;
                    si += 1;
                    continue;
                }
            }
            _ => {
                pi = unescape(pi);
                if is_end(path, si) {
                    finish!(is_end(pattern, pi));
                }
                if !is_end(pattern, pi) && pattern[pi] == path[si] {
                    pi += 1;
                    si += 1;
                    continue;
                }
            }
        }
        // Failed: let the last `*` take one more character.
        if let (Some(retry_p), Some(retry_s)) = (ptmp, stmp) {
            pi = retry_p;
            si = retry_s + 1;
            stmp = Some(si);
            continue;
        }
        finish!(false);
    }
}

/// `bracket`: whether `c` matches the bracket expression starting at `p`
/// (just after the `[`). Returns the index after the closing `]` on a
/// match, `None` otherwise or for an unterminated expression.
fn bracket(pattern: &[char], mut p: usize, c: char) -> Option<usize> {
    if p >= pattern.len() {
        return None;
    }
    let mut negated = false;
    if pattern[p] == '!' || pattern[p] == '^' {
        negated = true;
        p += 1;
    }
    let mut matched = false;
    while pattern.get(p) != Some(&']') {
        let mut t1 = p;
        if pattern.get(t1) == Some(&'\\') {
            t1 += 1;
        }
        if t1 >= pattern.len() {
            return None;
        }
        p = t1 + 1;
        if p >= pattern.len() {
            return None;
        }
        if pattern[p] == '-' && pattern.get(p + 1) != Some(&']') {
            let mut t2 = p + 1;
            if pattern.get(t2) == Some(&'\\') {
                t2 += 1;
            }
            if t2 >= pattern.len() {
                return None;
            }
            p = t2 + 1;
            if matched {
                continue;
            }
            if pattern[t1] == c || pattern[t2] == c || (pattern[t1] <= c && c <= pattern[t2]) {
                matched = true;
            }
        } else if !matched && pattern[t1] == c {
            matched = true;
        }
    }
    if matched == negated {
        None
    } else {
        Some(p + 1)
    }
}

/// `File.extname(path)` on a POSIX system: the last component's text from
/// its last dot, ignoring leading dots; `"."` for a name ending in a dot;
/// `""` when there is no such dot.
pub fn extname(path: &str) -> &str {
    let name = basename(path);
    let without_leading_dots = name.trim_start_matches('.');
    match without_leading_dots.rfind('.') {
        Some(dot) => &without_leading_dots[dot..],
        None => "",
    }
}

/// `File.basename(path)`: the last component, without trailing slashes;
/// `"/"` for a path of slashes.
pub fn basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return if path.is_empty() { "" } else { "/" };
    }
    match trimmed.rfind('/') {
        Some(slash) => &trimmed[slash + 1..],
        None => trimmed,
    }
}

/// `File.dirname(path)`.
pub fn dirname(path: &str) -> String {
    reek_core::config::ruby_dirname(path)
}

/// `File.expand_path(path)`.
pub fn expand_path(path: &str) -> String {
    reek_core::config::expand_path(path)
}

/// `Pathname#sub_ext(replacement)`: the path with its extension (see
/// [`extname`]) replaced.
pub fn sub_ext(path: &str, replacement: &str) -> String {
    let extension = extname(path);
    format!(
        "{}{replacement}",
        path.strip_suffix(extension).unwrap_or(path)
    )
}

/// `Pathname#chop_basename`: the path up to its last component, and that
/// component; `None` when there is no component left.
fn chop_basename(path: &str) -> Option<(&str, &str)> {
    let base = basename(path);
    if base.is_empty() || base == "/" {
        return None;
    }
    let index = path.rfind(base).expect("basename is part of the path");
    Some((&path[..index], base))
}

/// The components of `path` from the first, and what is left before them
/// (`""` for a relative path, `"/"` for an absolute one).
fn components(path: &str) -> (&str, Vec<&str>) {
    let mut prefix = path;
    let mut names = Vec::new();
    while let Some((rest, name)) = chop_basename(prefix) {
        prefix = rest;
        names.push(name);
    }
    names.reverse();
    (prefix, names)
}

/// `Pathname#cleanpath`: `.` components removed and `..` components
/// resolved against the ones before them, without touching the file system.
pub fn cleanpath(path: &str) -> String {
    let (prefix, names) = components(path);
    let mut cleaned: Vec<&str> = Vec::new();
    for name in names.into_iter().rev() {
        match name {
            "." => {}
            ".." => cleaned.insert(0, name),
            _ if cleaned.first() == Some(&"..") => {
                cleaned.remove(0);
            }
            _ => cleaned.insert(0, name),
        }
    }
    let absolute = basename(prefix) == "/";
    if absolute {
        while cleaned.first() == Some(&"..") {
            cleaned.remove(0);
        }
    }
    match (cleaned.is_empty(), absolute) {
        (true, true) => "/".to_string(),
        (true, false) => ".".to_string(),
        (false, true) => format!("/{}", cleaned.join("/")),
        (false, false) => cleaned.join("/"),
    }
}

/// `Pathname#+`: `other` when it is absolute, otherwise `other` appended to
/// `path`, with `other`'s leading `..` components taking components off
/// `path`.
pub fn join(path: &str, other: &str) -> String {
    let (other_prefix, mut other_names) = components(other);
    if !other_prefix.is_empty() {
        return other.to_string();
    }
    // Where each of `other`'s components starts in `other`.
    let mut starts = Vec::with_capacity(other_names.len());
    let mut offset = 0;
    for name in &other_names {
        let start = offset
            + other[offset..]
                .find(name)
                .expect("component is part of the path");
        starts.push(start);
        offset = start + name.len();
    }

    let mut prefix = path.to_string();
    loop {
        while other_names.first() == Some(&".") {
            other_names.remove(0);
            starts.remove(0);
        }
        let Some((rest, name)) = chop_basename(&prefix) else {
            break;
        };
        let (rest, name) = (rest.to_string(), name.to_string());
        prefix = rest;
        if name == "." {
            continue;
        }
        if name == ".." || other_names.first() != Some(&"..") {
            prefix.push_str(&name);
            break;
        }
        other_names.remove(0);
        starts.remove(0);
    }
    let has_component = chop_basename(&prefix).is_some();
    if !has_component && basename(&prefix).contains('/') {
        while other_names.first() == Some(&"..") {
            other_names.remove(0);
            starts.remove(0);
        }
    }
    match (starts.first(), has_component) {
        (Some(&start), true) => file_join(&prefix, &other[start..]),
        (Some(&start), false) => format!("{prefix}{}", &other[start..]),
        (None, true) => prefix,
        (None, false) => dirname(&prefix),
    }
}

/// `File.join(a, b)`: one `/` between the two.
pub fn file_join(a: &str, b: &str) -> String {
    match (a.ends_with('/'), b.starts_with('/')) {
        (true, true) => format!("{a}{}", &b[1..]),
        (false, false) => format!("{a}/{b}"),
        _ => format!("{a}{b}"),
    }
}

/// `Pathname#relative_path_from(base)`: the relative path from `base` to
/// `path`, both cleaned first.
///
/// Panics when one is absolute and the other is not, or when `base` has a
/// `..` component left after the common components, where Ruby raises
/// `ArgumentError`.
pub fn relative_path_from(path: &str, base: &str) -> String {
    let destination = cleanpath(path);
    let base = cleanpath(base);
    let (destination_prefix, destination_names) = components(&destination);
    let (base_prefix, base_names) = components(&base);
    assert_eq!(
        destination_prefix, base_prefix,
        "different prefix: {destination_prefix:?} and {base:?}"
    );
    let destination_names: Vec<&str> = destination_names
        .into_iter()
        .filter(|name| *name != ".")
        .collect();
    let base_names: Vec<&str> = base_names.into_iter().filter(|name| *name != ".").collect();
    let common = destination_names
        .iter()
        .zip(&base_names)
        .take_while(|(a, b)| a == b)
        .count();
    assert!(
        !base_names[common..].contains(&".."),
        "base_directory has ..: {base}"
    );
    let names: Vec<&str> = std::iter::repeat_n("..", base_names.len() - common)
        .chain(destination_names[common..].iter().copied())
        .collect();
    if names.is_empty() {
        ".".to_string()
    } else {
        names.join("/")
    }
}

/// One `/`-separated part of a glob pattern.
#[derive(Clone, Debug, PartialEq)]
enum GlobSegment {
    /// No wildcards: joined without reading the directory.
    Plain(String),
    /// Matched against each entry of the directory with [`fnmatch`].
    Magic(String),
    /// `**/`: zero or more directories, without following symbolic links
    /// or entering directories whose names start with `.`.
    Recursive,
}

/// `Dir.glob(pattern)` with no flags (sorted, as from Ruby 3.0): braces are
/// expanded first, then each pattern is matched against the file system
/// depth-first, with each directory's entries in byte order.
pub fn glob(pattern: &str) -> Vec<String> {
    let mut results = Vec::new();
    for expanded in brace_expand(pattern) {
        glob_one(&expanded, &mut results);
    }
    results
}

/// `ruby_brace_expand`: the patterns `{a,b}` stands for, in order. A `{`
/// without its `}` stands for no pattern.
fn brace_expand(pattern: &str) -> Vec<String> {
    let bytes = pattern.as_bytes();
    let (mut open, mut depth, mut i) = (None, 0, 0);
    let mut close = None;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'{' => {
                if depth == 0 {
                    open = Some(i);
                }
                depth += 1;
            }
            b'}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    close = Some(i);
                    break;
                }
            }
            _ => {}
        }
        i += 1;
    }
    let (open, close) = match (open, close) {
        (Some(open), Some(close)) => (open, close),
        (None, _) => return vec![pattern.to_string()],
        (Some(_), None) => return Vec::new(),
    };
    let (head, body, tail) = (
        &pattern[..open],
        &pattern[open + 1..close],
        &pattern[close + 1..],
    );
    let mut alternatives = Vec::new();
    let (mut start, mut depth, mut i) = (0, 0, 0);
    let body_bytes = body.as_bytes();
    while i < body_bytes.len() {
        match body_bytes[i] {
            b'\\' => i += 1,
            b'{' => depth += 1,
            b'}' => depth -= 1,
            b',' if depth == 0 => {
                alternatives.push(&body[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    alternatives.push(&body[start..]);
    alternatives
        .into_iter()
        .flat_map(|alternative| brace_expand(&format!("{head}{alternative}{tail}")))
        .collect()
}

fn glob_one(pattern: &str, results: &mut Vec<String>) {
    let (root, rest) = match pattern.strip_prefix('/') {
        Some(rest) => ("/".to_string(), rest),
        None => (String::new(), pattern),
    };
    let directories_only = rest.ends_with('/');
    let parts: Vec<&str> = rest.split('/').filter(|part| !part.is_empty()).collect();
    let segments: Vec<GlobSegment> = parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            if *part == "**" && (index + 1 < parts.len() || directories_only) {
                GlobSegment::Recursive
            } else if *part == "**" {
                GlobSegment::Magic("*".to_string())
            } else if part.contains(['*', '?', '[']) {
                GlobSegment::Magic(part.to_string())
            } else {
                GlobSegment::Plain(unescape(part))
            }
        })
        .collect();
    if segments.is_empty() {
        return;
    }
    if segments == [GlobSegment::Recursive] && !root.is_empty() {
        results.push(root.clone());
    }
    glob_walk(&root, &[&segments[..]], directories_only, results);
}

/// `\x` stands for `x` in a segment without wildcards.
fn unescape(part: &str) -> String {
    let mut unescaped = String::with_capacity(part.len());
    let mut chars = part.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                unescaped.push(next);
            }
        } else {
            unescaped.push(c);
        }
    }
    unescaped
}

/// Joins `prefix` (empty, or ending in `/` for the root) and `name`.
fn glob_join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() || prefix.ends_with('/') {
        format!("{prefix}{name}")
    } else {
        format!("{prefix}/{name}")
    }
}

/// Matches the pattern lists still to match below `path`. Each list is the
/// rest of one pattern; `**/` makes several.
fn glob_walk(
    path: &str,
    lists: &[&[GlobSegment]],
    directories_only: bool,
    results: &mut Vec<String>,
) {
    // Lists whose next segment is plain go straight to the joined path.
    let mut plain: Vec<(String, Vec<&[GlobSegment]>)> = Vec::new();
    let mut magic: Vec<&[GlobSegment]> = Vec::new();
    for list in lists {
        match &list[0] {
            GlobSegment::Plain(name) => {
                match plain.iter_mut().find(|(existing, _)| existing == name) {
                    Some((_, rest)) => rest.push(&list[1..]),
                    None => plain.push((name.clone(), vec![&list[1..]])),
                }
            }
            GlobSegment::Magic(_) => magic.push(list),
            GlobSegment::Recursive => {
                magic.push(list);
                // Zero directories: the rest applies here too. With no
                // rest, this path itself was the match (see `glob_visit`).
                if list.len() > 1 {
                    magic.push(&list[1..]);
                }
            }
        }
    }
    for (name, rests) in plain {
        let joined = glob_join(path, &name);
        let Ok(metadata) = std::fs::symlink_metadata(&joined) else {
            continue;
        };
        let is_directory = metadata.is_dir()
            || (metadata.file_type().is_symlink()
                && std::fs::metadata(&joined).is_ok_and(|m| m.is_dir()));
        glob_visit(&joined, is_directory, &rests, directories_only, results);
    }
    if magic.is_empty() {
        return;
    }
    let directory = if path.is_empty() { "." } else { path };
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut entries: Vec<(String, std::fs::FileType)> = entries
        .flatten()
        .filter_map(|entry| {
            Some((
                entry.file_name().into_string().ok()?,
                entry.file_type().ok()?,
            ))
        })
        .collect();
    entries.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    for (name, file_type) in entries {
        let joined = glob_join(path, &name);
        let real_directory = file_type.is_dir();
        let is_directory = real_directory
            || (file_type.is_symlink() && std::fs::metadata(&joined).is_ok_and(|m| m.is_dir()));
        let mut rests: Vec<&[GlobSegment]> = Vec::new();
        for list in &magic {
            match &list[0] {
                GlobSegment::Recursive => {
                    if real_directory && !name.starts_with('.') {
                        rests.push(list);
                    }
                }
                GlobSegment::Magic(pattern) => {
                    if fnmatch(pattern, &name, true, false) {
                        rests.push(&list[1..]);
                    }
                }
                // The rest after `**/` (zero directories) can start with a
                // plain name: it matches the entry of that name.
                GlobSegment::Plain(plain_name) => {
                    if *plain_name == name {
                        rests.push(&list[1..]);
                    }
                }
            }
        }
        if !rests.is_empty() {
            glob_visit(&joined, is_directory, &rests, directories_only, results);
        }
    }
}

/// A path that matched the segments before `rests`: yields it when a
/// pattern ends here, then matches the rest below it.
fn glob_visit(
    path: &str,
    is_directory: bool,
    rests: &[&[GlobSegment]],
    directories_only: bool,
    results: &mut Vec<String>,
) {
    let ends_here = |rest: &&[GlobSegment]| rest.is_empty() || *rest == [GlobSegment::Recursive];
    if rests.iter().any(ends_here) {
        if !directories_only {
            results.push(path.to_string());
        } else if is_directory {
            results.push(format!("{path}/"));
        }
    }
    let below: Vec<&[GlobSegment]> = rests
        .iter()
        .copied()
        .filter(|rest| !rest.is_empty())
        .collect();
    if !below.is_empty() && is_directory {
        glob_walk(path, &below, directories_only, results);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected values from `File.fnmatch?` under Ruby 3.3.
    #[test]
    fn matches_like_ruby() {
        let cases: &[(&str, &str, bool, bool)] = &[
            ("cat", "cat", false, true),
            ("cat", "category", false, false),
            ("c{at,ub}s", "cats", false, false),
            ("c{at,ub}s", "c{at,ub}s", false, true),
            ("c?t", "cat", false, true),
            ("c??t", "cat", false, false),
            ("c*", "cats", false, true),
            ("c*t", "c/a/b/t", false, true),
            ("ca[a-z]", "cat", false, true),
            ("ca[^t]", "cat", false, false),
            ("ca[!t]", "cab", false, true),
            ("cat", "CAT", false, false),
            ("?", "/", false, true),
            ("?", "/", true, false),
            ("*", "/", false, true),
            ("*", "/", true, false),
            ("[/]", "/", false, true),
            ("[/]", "/", true, false),
            ("\\?", "?", false, true),
            ("\\a", "a", false, true),
            ("\\[", "[", false, true),
            ("[]", "]", false, false),
            ("[a", "a", false, false),
            ("*", ".profile", false, false),
            (".*", ".profile", false, true),
            ("*", "dave/.profile", false, true),
            ("*/*", "dave/.profile", true, false),
            ("**/*", "dave/.profile", true, false),
            ("**/foo", "a/b/c/foo", true, true),
            ("**/foo", "/a/b/c/foo", true, true),
            ("**/foo", "c:/a/b/c/foo", true, true),
            ("**/foo", "a/.b/c/foo", true, false),
            ("**/foo", "foo", true, true),
            ("**/*.rb", "lib/a/b.rb", true, true),
            ("/home/x/lib/*", "/home/x/lib/a.rb", true, true),
            ("/home/x/lib/*", "/home/x/lib/a/b.rb", true, false),
            ("/home/x/*.rb", "/home/x/lib/a/b.rb", false, true),
            ("/home/x/lib", "/home/x/lib", true, true),
            ("*.rb", "é.rb", false, true),
            ("[é-ü]", "ñ", false, true),
            ("a*b*c", "aXbYbZc", false, true),
            ("a*b*c", "aXbYbZ", false, false),
        ];
        for &(pattern, path, pathname, expected) in cases {
            assert_eq!(
                fnmatch(pattern, path, pathname, false),
                expected,
                "fnmatch({pattern:?}, {path:?}, {pathname})"
            );
        }
    }

    /// Expected values from `File.fnmatch?` with `File::FNM_EXTGLOB` under
    /// Ruby 3.3.
    #[test]
    fn matches_braces_like_ruby_with_extglob() {
        let cases: &[(&str, &str, bool, bool)] = &[
            ("c{at,ub}s", "cats", false, true),
            ("c{at,ub}s", "cubs", false, true),
            ("c{at,ub}s", "c{at,ub}s", false, false),
            ("c\\{at,ub}s", "c{at,ub}s", false, true),
            ("{app,lib}/**/*.rb", "lib/a/b.rb", true, true),
            ("{app,lib}/**/*.rb", "spec/a_spec.rb", true, false),
            ("db/{schema,seeds}.rb", "db/seeds.rb", true, true),
            ("a{b,c{d,e}}f", "acef", false, true),
            ("c{at", "c{at", false, false),
            ("a}", "a}", false, true),
            ("vendor/**/*", "vendor/a/b.rb", true, true),
            ("vendor/**/*", "vendor/.a/b.rb", true, false),
        ];
        for &(pattern, path, pathname, expected) in cases {
            assert_eq!(
                fnmatch(pattern, path, pathname, true),
                expected,
                "fnmatch({pattern:?}, {path:?}, {pathname}, extglob)"
            );
        }
    }

    /// Expected values from Ruby 3.3.
    #[test]
    fn path_functions_follow_ruby() {
        assert_eq!(extname("a/b.rb"), ".rb");
        assert_eq!(extname(".rb"), "");
        assert_eq!(extname("a."), ".");
        assert_eq!(extname("a.b/c"), "");
        assert_eq!(basename("a/b/"), "b");
        assert_eq!(basename("/"), "/");
        assert_eq!(sub_ext("lib/a.rb", ".html"), "lib/a.html");
        assert_eq!(sub_ext("bin/tool", ".html"), "bin/tool.html");
        assert_eq!(sub_ext(".rb", ".html"), ".rb.html");
        assert_eq!(cleanpath("./a.rb"), "a.rb");
        assert_eq!(cleanpath("a/../b"), "b");
        assert_eq!(cleanpath("../a/./b/.."), "../a");
        assert_eq!(cleanpath("/../a"), "/a");
        assert_eq!(cleanpath("a/.."), ".");
        assert_eq!(cleanpath("a//b/"), "a/b");
        assert_eq!(join("/a/b", "c/d"), "/a/b/c/d");
        assert_eq!(join("/a/b", "../c"), "/a/c");
        assert_eq!(join("/a/b", "/c"), "/c");
        assert_eq!(join("a", "../.."), "..");
        assert_eq!(join("/", ".."), "/");
        assert_eq!(join("/a/", "b"), "/a/b");
        assert_eq!(join("/a", "."), "/a");
        assert_eq!(join("/tmp/rc", "assets/x.css"), "/tmp/rc/assets/x.css");
        assert_eq!(
            relative_path_from("/tmp/rc/assets/x.css", "/tmp/rc/lib/a"),
            "../../assets/x.css"
        );
        assert_eq!(
            relative_path_from("/tmp/rc/overview.html", "/tmp/rc"),
            "overview.html"
        );
        assert_eq!(relative_path_from("/tmp/rc", "/tmp/rc"), ".");
        assert_eq!(relative_path_from("a/b", "a/c/d"), "../../b");
    }

    #[test]
    fn brace_expansion_keeps_order() {
        assert_eq!(brace_expand("{z,b}/*.rb"), ["z/*.rb", "b/*.rb"]);
        assert_eq!(brace_expand("a{b,c{d,e}}f"), ["abf", "acdf", "acef"]);
        assert_eq!(brace_expand("a}"), ["a}"]);
        assert!(brace_expand("c{at").is_empty());
        assert!(brace_expand("a{b{c,x}").is_empty());
        assert_eq!(brace_expand("plain"), ["plain"]);
    }

    #[test]
    fn glob_walks_sorted_depth_first() {
        let root = std::env::temp_dir().join(format!("rubycritic-glob-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for directory in ["b", "b.rb.d", "c/.hidden", ".dot", "z"] {
            std::fs::create_dir_all(root.join(directory)).unwrap();
        }
        for file in [
            "a.rb",
            "b.rb",
            "b/c.rb",
            "b/d.txt",
            "c/.hidden/x.rb",
            "c/e.rb",
            ".dot/y.rb",
            ".f.rb",
            "z/w.rb",
            "B.rb",
        ] {
            std::fs::write(root.join(file), "").unwrap();
        }
        std::os::unix::fs::symlink("c", root.join("link")).unwrap();
        std::os::unix::fs::symlink("a.rb", root.join("alias.rb")).unwrap();
        let base = root.to_string_lossy().into_owned();
        let relative = |paths: Vec<String>| -> Vec<String> {
            paths
                .into_iter()
                .map(|path| path.strip_prefix(&format!("{base}/")).unwrap().to_string())
                .collect()
        };
        assert_eq!(
            relative(glob(&format!("{base}/**/*.rb"))),
            ["B.rb", "a.rb", "alias.rb", "b/c.rb", "b.rb", "c/e.rb", "z/w.rb"]
        );
        assert_eq!(
            relative(glob(&format!("{base}/{{z,b}}/*.rb"))),
            ["z/w.rb", "b/c.rb"]
        );
        assert_eq!(relative(glob(&format!("{base}/c/**"))), ["c/e.rb"]);
        std::fs::create_dir_all(root.join("b/deep")).unwrap();
        assert_eq!(glob(&format!("{base}/**/"))[0], format!("{base}/"));
        assert_eq!(
            relative(glob(&format!("{base}/**/"))[1..].to_vec()),
            ["b/", "b/deep/", "b.rb.d/", "c/", "z/"]
        );
        assert_eq!(relative(glob(&format!("{base}/b/**/"))), ["b/", "b/deep/"]);
        std::fs::remove_dir(root.join("b/deep")).unwrap();
        assert_eq!(
            relative(glob(&format!("{base}/*"))),
            ["B.rb", "a.rb", "alias.rb", "b", "b.rb", "b.rb.d", "c", "link", "z"]
        );
        assert_eq!(relative(glob(&format!("{base}/link/*.rb"))), ["link/e.rb"]);
        assert_eq!(relative(glob(&format!("{base}/a.rb"))), ["a.rb"]);
        assert!(glob(&format!("{base}/missing.rb")).is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// Expected values from `Dir.glob` under Ruby 3.3.
    #[test]
    fn glob_matches_plain_names_after_recursion() {
        let root =
            std::env::temp_dir().join(format!("rubycritic-glob-plain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for directory in [
            "src/admin/app",
            "src/app",
            "src/x/y/app",
            "src/.hidden/app",
            "lib",
        ] {
            std::fs::create_dir_all(root.join(directory)).unwrap();
        }
        std::fs::write(root.join("src/admin/app/a.rb"), "").unwrap();
        std::fs::write(root.join("src/app/b.rb"), "").unwrap();
        let base = root.to_string_lossy().into_owned();
        let relative = |paths: Vec<String>| -> Vec<String> {
            paths
                .into_iter()
                .map(|path| path.strip_prefix(&format!("{base}/")).unwrap().to_string())
                .collect()
        };
        assert_eq!(
            relative(glob(&format!("{base}/src/**/app"))),
            ["src/admin/app", "src/app", "src/x/y/app"]
        );
        assert_eq!(
            relative(glob(&format!("{base}/**/app"))),
            ["src/admin/app", "src/app", "src/x/y/app"]
        );
        assert_eq!(
            relative(glob(&format!("{base}/src/**/app/*.rb"))),
            ["src/admin/app/a.rb", "src/app/b.rb"]
        );
        assert_eq!(
            relative(glob(&format!("{base}/src/**/.hidden"))),
            ["src/.hidden"]
        );
        assert_eq!(
            relative(glob(&format!("{base}/**/app/"))),
            ["src/admin/app/", "src/app/", "src/x/y/app/"]
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
