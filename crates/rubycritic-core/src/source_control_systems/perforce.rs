//! `SourceControlSystem::Perforce`.

use std::collections::HashMap;

use super::git::current_directory;
use super::shell::backticks;
use crate::error::{Error, Result};
use crate::ruby_file::file_join;

/// `PERFORCE_FSTAT_OPTS`.
const PERFORCE_FSTAT_OPTS: &str =
    "-F \"clientFile=*.rb\" -T clientFile,headRev,headTime,headChange,action";

/// `PerforceStats`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct PerforceStats {
    filename: String,
    revision: Option<String>,
    last_commit: Option<String>,
    opened: bool,
    head: Option<String>,
}

/// `Perforce.supported?`: `P4CLIENT` is set, `p4` is in `PATH` and the
/// current directory is inside the client root.
pub fn supported() -> Result<bool> {
    let p4_client = std::env::var("P4CLIENT").unwrap_or_default();
    Ok(p4_installed() && !p4_client.is_empty() && in_client_directory()?)
}

/// `Perforce.p4_installed?`: `File.executable?` on `p4` in each `PATH`
/// directory.
fn p4_installed() -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|directory| {
        let candidate = directory.join("p4");
        std::ffi::CString::new(candidate.to_string_lossy().as_bytes())
            .is_ok_and(|path| unsafe { libc::access(path.as_ptr(), libc::X_OK) } == 0)
    })
}

/// `Perforce.in_client_directory?`: the `Client root` and `Current
/// directory` lines of `p4 info`, in the order `p4` prints them.
fn in_client_directory() -> Result<bool> {
    let output = backticks("p4 info")?;
    let info: Vec<String> = output
        .stdout
        .split_inclusive('\n')
        .filter(|line| line.starts_with("Client root") || line.starts_with("Current directory"))
        .map(|line| {
            let value = line.rsplit(": ").next().unwrap_or(line);
            super::mercurial::chomp(value).to_string()
        })
        .collect();
    match (info.first(), info.get(1)) {
        (Some(client_directory), Some(current_directory)) => {
            Ok(child(client_directory, current_directory))
        }
        _ => Err(Error::exception(
            "NoMethodError",
            "undefined method 'size' for nil",
        )),
    }
}

/// `Perforce.child?(root, target)`.
fn child(root: &str, target: &str) -> bool {
    let root_size = root.chars().count();
    let target_chars: Vec<char> = target.chars().collect();
    if target_chars.len() < root_size {
        return false;
    }
    target_chars[..root_size].iter().collect::<String>() == root
        && (target_chars.len() == root_size || target_chars[root_size] == '/')
}

/// `SourceControlSystem::Perforce`: `p4 fstat` is read on first use.
#[derive(Debug, Default)]
pub struct Perforce {
    perforce_files: Option<HashMap<String, PerforceStats>>,
}

impl Perforce {
    fn perforce_files(&mut self) -> Result<&HashMap<String, PerforceStats>> {
        if self.perforce_files.is_none() {
            self.perforce_files = Some(build_file_cache()?);
        }
        Ok(self.perforce_files.as_ref().expect("set above"))
    }

    fn stats_for(&mut self, path: &str) -> Result<PerforceStats> {
        let key = key_file(path)?;
        self.perforce_files()?
            .get(&key)
            .cloned()
            .ok_or_else(|| Error::exception("NoMethodError", "undefined method 'revision' for nil"))
    }

    /// `revisions_count(path)`: the head revision.
    pub fn revisions_count(&mut self, path: &str) -> Result<i64> {
        Ok(self
            .stats_for(path)?
            .revision
            .as_deref()
            .map_or(0, crate::ruby_string::to_i))
    }

    /// `date_of_last_commit(path)`: the head time in the local time zone.
    pub fn date_of_last_commit(&mut self, path: &str) -> Result<String> {
        let last_commit = self.stats_for(path)?.last_commit;
        let Some(seconds) = last_commit
            .as_deref()
            .and_then(|text| text.trim().parse::<i64>().ok())
        else {
            return Err(Error::exception(
                "ArgumentError",
                "invalid date or strptime format - `' `%s'",
            ));
        };
        Ok(local_time(seconds))
    }

    /// `revision?`: some file is opened.
    pub fn revision(&mut self) -> Result<bool> {
        Ok(self.perforce_files()?.values().any(|stats| stats.opened))
    }

    /// `head_reference`: the highest head change.
    pub fn head_reference(&mut self) -> Result<Option<String>> {
        let mut best: Option<&String> = None;
        for head in self
            .perforce_files()?
            .values()
            .filter_map(|stats| stats.head.as_ref())
        {
            if best
                .is_none_or(|best| crate::ruby_string::to_i(head) > crate::ruby_string::to_i(best))
            {
                best = Some(head);
            }
        }
        Ok(best.cloned())
    }
}

/// `Perforce.build_file_cache`: the `p4 fstat` records, separated by blank
/// lines.
fn build_file_cache() -> Result<HashMap<String, PerforceStats>> {
    let output = backticks(&format!(
        "p4 fstat {PERFORCE_FSTAT_OPTS} {}...",
        current_directory()?
    ))?;
    let mut file_cache = HashMap::new();
    let mut lines: Vec<&str> = Vec::new();
    for line in output.stdout.split_inclusive('\n') {
        if super::mercurial::chomp(line).is_empty() {
            insert_file_cache(&mut file_cache, &mut lines)?;
        } else {
            lines.push(line);
        }
    }
    if !lines.is_empty() {
        insert_file_cache(&mut file_cache, &mut lines)?;
    }
    Ok(file_cache)
}

fn insert_file_cache(
    file_cache: &mut HashMap<String, PerforceStats>,
    lines: &mut Vec<&str>,
) -> Result<()> {
    let stats = compute_cache_lines(lines)?;
    file_cache.insert(stats.filename.clone(), stats);
    lines.clear();
    Ok(())
}

/// `Perforce.compute_cache_lines(lines)`: each line's words after the
/// first, as key and value pairs.
fn compute_cache_lines(lines: &[&str]) -> Result<PerforceStats> {
    let words: Vec<&str> = lines
        .iter()
        .flat_map(|line| line.split_whitespace().skip(1))
        .collect();
    if !words.len().is_multiple_of(2) {
        return Err(Error::exception(
            "ArgumentError",
            "odd number of arguments for Hash",
        ));
    }
    let mut fields: HashMap<&str, &str> = HashMap::new();
    for pair in words.chunks(2) {
        fields.insert(pair[0], pair[1]);
    }
    let client_file = fields
        .get("clientFile")
        .ok_or_else(|| Error::exception("NoMethodError", "undefined method 'downcase' for nil"))?;
    Ok(PerforceStats {
        filename: normalized_file_path(client_file),
        revision: fields.get("headRev").map(|value| value.to_string()),
        last_commit: fields.get("headTime").map(|value| value.to_string()),
        opened: fields.contains_key("action"),
        head: fields.get("headChange").map(|value| value.to_string()),
    })
}

/// `Perforce.key_file(source_file_path)`.
fn key_file(source_file_path: &str) -> Result<String> {
    Ok(normalized_file_path(&file_join(
        &current_directory()?,
        source_file_path,
    )))
}

/// `Perforce.normalized_file_path(file_path)`.
fn normalized_file_path(file_path: &str) -> String {
    file_path.to_lowercase().replace('\\', "/")
}

/// `Time.at(seconds).strftime('%Y-%m-%d %H:%M:%S %z')` in the local time
/// zone.
fn local_time(seconds: i64) -> String {
    let time = seconds as libc::time_t;
    let mut parts: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&time, &mut parts) };
    let offset_minutes = parts.tm_gmtoff / 60;
    let sign = if offset_minutes < 0 { '-' } else { '+' };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {sign}{:02}{:02}",
        parts.tm_year + 1900,
        parts.tm_mon + 1,
        parts.tm_mday,
        parts.tm_hour,
        parts.tm_min,
        parts.tm_sec,
        offset_minutes.abs() / 60,
        offset_minutes.abs() % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fstat_records_become_stats() {
        let lines = [
            "... clientFile C:\\Work\\App.rb\n",
            "... headRev 4\n",
            "... headChange 17\n",
            "... action edit\n",
        ];
        let stats = compute_cache_lines(&lines).unwrap();
        assert_eq!(stats.filename, "c:/work/app.rb");
        assert_eq!(stats.revision.as_deref(), Some("4"));
        assert!(stats.opened);
        assert!(child("/client", "/client/app"));
        assert!(!child("/client", "/clientx"));
    }
}
