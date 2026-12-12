//! `SourceControlSystem::Mercurial`.

use super::shell::{backticks, shellescape};
use crate::error::Result;

/// `Mercurial.supported?`: `hg verify` succeeds.
pub fn supported() -> Result<bool> {
    Ok(backticks("hg verify 2>&1")?.success)
}

/// `revisions_count(path)`: one character per changeset.
pub fn revisions_count(path: &str) -> Result<i64> {
    let output = backticks(&format!("hg log {} --template '1'", shellescape(path)))?;
    Ok(output.stdout.chars().count() as i64)
}

/// `date_of_last_commit(path)`.
pub fn date_of_last_commit(path: &str) -> Result<String> {
    let output = backticks(&format!(
        "hg log {} --template '{{date|isodate}}' --limit 1",
        shellescape(path)
    ))?;
    Ok(chomp(&output.stdout).to_string())
}

/// `String#chomp`: one trailing `\n`, `\r\n` or `\r` removed.
pub fn chomp(text: &str) -> &str {
    text.strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .or_else(|| text.strip_suffix('\r'))
        .unwrap_or(text)
}
