//! `SourceControlSystem::Git`, with `Git::Churn` and `Git::Renames`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use super::mercurial::chomp;
use super::shell::{backticks, which, Output};
use crate::error::{Error, Result};
use crate::ruby_file::{basename, dirname, expand_path};

/// `GIT_EXECUTABLE`: `git` in `PATH`, or nothing (Ruby interpolates `nil`
/// as an empty string).
fn git_executable() -> &'static str {
    static EXECUTABLE: OnceLock<String> = OnceLock::new();
    EXECUTABLE.get_or_init(|| which("git").unwrap_or_default())
}

/// `Git.git(arg)`: `` `#{GIT_EXECUTABLE} #{arg}` ``.
pub fn git(arg: &str) -> Result<Output> {
    backticks(&format!("{} {arg}", git_executable()))
}

/// `Git.git(arg)` run in `directory`, as inside `Dir.chdir(directory)`.
fn git_in(directory: &str, arg: &str) -> Result<Output> {
    let output = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(format!("{} {arg}", git_executable()))
        .current_dir(directory)
        .stdin(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|error| Error::io(&error, "rb_f_backquote", arg))?;
    Ok(Output {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        success: output.status.success(),
    })
}

/// `Git.supported?`: `git branch` succeeds, or a path given is inside a
/// directory with a `.git` directory.
pub fn supported(paths: &[String]) -> Result<bool> {
    if git("branch 2>&1")?.success {
        return Ok(true);
    }
    Ok(paths
        .iter()
        .any(|path| check_git_repository(&expand_path(path))))
}

/// `Git.check_git_repository?(path)`: `path` or a directory above it, but
/// not `/`, has a `.git` directory.
fn check_git_repository(path: &str) -> bool {
    git_directory_above(path).is_some()
}

/// The first of `path` and the directories above it, but not `/`, with a
/// `.git` directory.
fn git_directory_above(path: &str) -> Option<String> {
    let mut current = expand_path(path);
    while current != dirname(&current) {
        if Path::new(&current).join(".git").is_dir() {
            return Some(current);
        }
        current = dirname(&current);
    }
    None
}

/// `Git#head_reference`: `git rev-parse --verify HEAD`, chomped (`chomp!`
/// gives `nil` when there is no newline to remove), and whether the
/// command succeeded.
pub fn head_reference() -> Result<(Option<String>, bool)> {
    let output = git("rev-parse --verify HEAD")?;
    let chomped = chomp(&output.stdout);
    let reference = (chomped.len() != output.stdout.len()).then(|| chomped.to_string());
    Ok((reference, output.success))
}

/// `Git#revision?`.
pub fn revision() -> Result<bool> {
    let (reference, success) = head_reference()?;
    Ok(reference.is_some() && success)
}

/// `Git.switch_branch(branch)`: aborts when there are uncommitted
/// changes. `Git.uncommitted_changes` is read once per run.
pub fn switch_branch(branch: &str) -> Result<()> {
    static UNCOMMITTED_CHANGES: OnceLock<String> = OnceLock::new();
    let changes = match UNCOMMITTED_CHANGES.get() {
        Some(changes) => changes.clone(),
        None => {
            let output = git("diff-index HEAD --")?;
            let chomped = chomp(&output.stdout);
            let changes = if chomped.len() != output.stdout.len() {
                chomped.to_string()
            } else {
                String::new()
            };
            UNCOMMITTED_CHANGES.get_or_init(|| changes).clone()
        }
    };
    if !changes.is_empty() {
        return Err(Error::Abort(format!(
            "Uncommitted changes are present: {changes}"
        )));
    }
    git(&format!("checkout {branch}"))?;
    Ok(())
}

/// `Git.modified_files`: the second field of each `git diff --name-status`
/// line between the branches, except deletions.
pub fn modified_files(base_branch: &str, feature_branch: &str) -> Result<Vec<String>> {
    let output = backticks(&format!(
        "git diff --name-status {base_branch} {feature_branch}"
    ))?;
    Ok(output
        .stdout
        .split('\n')
        .filter(|line| !line.starts_with('D'))
        .filter_map(|line| line.split('\t').nth(1))
        .map(str::to_string)
        .collect())
}

/// `Git.current_branch`: the starred line of `git branch`, without `* `,
/// and for a detached HEAD the commit it is at.
pub fn current_branch() -> Result<String> {
    let output = backticks("git branch")?;
    let Some(star) = output.stdout.find('*') else {
        return Err(Error::exception(
            "NoMethodError",
            "undefined method '[]' for nil",
        ));
    };
    let line = output.stdout[star..].split('\n').next().unwrap_or_default();
    let branch = line.replace("* ", "");
    match branch
        .strip_suffix(')')
        .and_then(|inner| inner.split_once("(HEAD detached at "))
    {
        Some((before, commit)) => Ok(format!("{before}{commit}")),
        None => Ok(branch),
    }
}

/// `SourceControlSystem::Git`: its `Churn` is read on first use.
#[derive(Debug)]
pub struct Git {
    paths: Vec<String>,
    churn_after: Option<String>,
    churn: Option<Churn>,
}

impl Git {
    pub fn new(paths: &[String], churn_after: Option<&str>) -> Self {
        Git {
            paths: paths.to_vec(),
            churn_after: churn_after.map(str::to_string),
            churn: None,
        }
    }

    fn churn(&mut self) -> Result<&Churn> {
        if self.churn.is_none() {
            self.churn = Some(Churn::new(self.churn_after.as_deref(), &self.paths)?);
        }
        Ok(self.churn.as_ref().expect("set above"))
    }

    pub fn revisions_count(&mut self, path: &str) -> Result<i64> {
        Ok(self.churn()?.stats(path).count)
    }

    pub fn date_of_last_commit(&mut self, path: &str) -> Result<Option<String>> {
        Ok(self.churn()?.stats(path).date)
    }
}

/// `Git::Stats`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub count: i64,
    pub date: Option<String>,
}

/// `Git::Renames`: each old name maps to the file's current name.
#[derive(Debug, Default)]
struct Renames {
    data: HashMap<String, String>,
}

impl Renames {
    fn renamed(&mut self, from: &str, to: &str) {
        let current = self.current(to).to_string();
        self.data.insert(from.to_string(), current);
    }

    fn current<'a>(&'a self, name: &'a str) -> &'a str {
        self.data.get(name).map_or(name, String::as_str)
    }
}

/// `Git::Churn`: how many commits changed each file and the date of the
/// latest, from `git log --follow` over each path.
#[derive(Debug)]
pub struct Churn {
    git_root: String,
    stats: HashMap<String, Stats>,
}

impl Churn {
    pub fn new(churn_after: Option<&str>, paths: &[String]) -> Result<Self> {
        let git_root = find_git_root(paths)?;
        // `Dir.pwd` inside `Dir.chdir(@git_root)`: symlinks resolved.
        let current_directory = std::fs::canonicalize(&git_root)
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|_| git_root.clone());
        let mut reader = LogReader {
            git_root: git_root.clone(),
            current_directory,
            date: None,
            stats: HashMap::new(),
            renames: Renames::default(),
            git_top_level: None,
        };
        for path in paths {
            let command = git_log_command(&git_root, churn_after, path);
            let output = git_in(&git_root, &command)?;
            for line in output.stdout.split('\n').filter(|line| !line.is_empty()) {
                reader.process_line(line)?;
            }
        }
        Ok(Churn {
            git_root,
            stats: reader.stats,
        })
    }

    /// `stats(path)`: by the path as given, then relative to the git root,
    /// then (for a relative path) expanded from the git root.
    pub fn stats(&self, path: &str) -> Stats {
        if let Some(stats) = self.stats.get(path) {
            return stats.clone();
        }
        let absolute_path = expand_path(path);
        if absolute_path.starts_with(&self.git_root) {
            return match ruby_slice_from(&absolute_path, self.git_root.len() + 1) {
                Some(relative_path) => self.stats.get(relative_path).cloned().unwrap_or_default(),
                None => Stats::default(),
            };
        }
        if !path.starts_with('/') {
            let absolute_path = expand_path(&format!("{}/{path}", self.git_root));
            return self.stats.get(&absolute_path).cloned().unwrap_or_default();
        }
        Stats::default()
    }
}

/// `find_git_root`: the first directory with a `.git` directory at or above
/// a path, or the current directory.
fn find_git_root(paths: &[String]) -> Result<String> {
    if let Some(root) = paths.iter().find_map(|path| git_directory_above(path)) {
        return Ok(root);
    }
    current_directory()
}

pub(crate) fn current_directory() -> Result<String> {
    std::env::current_dir()
        .map(|directory| directory.to_string_lossy().into_owned())
        .map_err(|error| Error::io(&error, "getcwd", "."))
}

fn git_log_command(git_root: &str, churn_after: Option<&str>, path: &str) -> String {
    let after_clause = churn_after
        .map(|date| format!("--after='{date}' "))
        .unwrap_or_default();
    let relative_path = make_relative_to_git_root(git_root, path);
    format!("log --all --date=iso --follow --format='format:date:%x09%ad' --name-status {after_clause}{relative_path}")
}

/// `make_relative_to_git_root(path)`.
fn make_relative_to_git_root(git_root: &str, path: &str) -> String {
    let absolute_path = expand_path(path);
    if absolute_path.starts_with(git_root) {
        ruby_slice_from(&absolute_path, git_root.len() + 1)
            .unwrap_or(".")
            .to_string()
    } else {
        path.to_string()
    }
}

/// `text[start..]`: `""` at the end, `nil` past it.
fn ruby_slice_from(text: &str, start: usize) -> Option<&str> {
    text.get(start..)
}

/// The state `Churn` keeps while it reads `git log`.
struct LogReader {
    git_root: String,
    current_directory: String,
    date: Option<String>,
    stats: HashMap<String, Stats>,
    renames: Renames,
    git_top_level: Option<String>,
}

impl LogReader {
    /// `process_line(line)`.
    fn process_line(&mut self, line: &str) -> Result<()> {
        let mut fields: Vec<&str> = line.split('\t').collect();
        while fields.last() == Some(&"") {
            fields.pop();
        }
        let (operation, rest) = fields
            .split_first()
            .map_or(("", &[][..]), |(first, rest)| (*first, rest));
        if operation.starts_with("date:") {
            self.date = rest.first().map(|date| date.to_string());
        } else if operation.starts_with(['R', 'C']) {
            let (Some(from), Some(to)) = (rest.first(), rest.get(1)) else {
                return Err(Error::exception(
                    "ArgumentError",
                    "wrong number of arguments",
                ));
            };
            self.renames.renamed(from, to);
            self.process_file(to);
        } else {
            let filename = self.filename_for_subdirectory(rest.first().copied())?;
            if let Some(filename) = filename {
                self.process_file(&filename);
            }
        }
        Ok(())
    }

    /// `filename_for_subdirectory(filename)`: inside `Dir.chdir(@git_root)`,
    /// `Dir.pwd` is the git root with symlinks resolved. When it equals the
    /// git root and is below git's top level, its last component is taken
    /// off the front of the name.
    fn filename_for_subdirectory(&mut self, filename: Option<&str>) -> Result<Option<String>> {
        let current_directory = self.current_directory.clone();
        let Some(filename) = filename else {
            return Ok(None);
        };
        if self.git_root != current_directory {
            return Ok(Some(filename.to_string()));
        }
        let git_path = self.git_top_level()?;
        if current_directory.len() > git_path.len() {
            let prefix = format!("{}/", basename(&current_directory));
            return Ok(Some(
                filename
                    .strip_prefix(&prefix)
                    .unwrap_or(filename)
                    .to_string(),
            ));
        }
        Ok(Some(filename.to_string()))
    }

    fn git_top_level(&mut self) -> Result<String> {
        if self.git_top_level.is_none() {
            let output = git_in(&self.git_root, "rev-parse --show-toplevel")?;
            self.git_top_level = Some(output.stdout.trim().to_string());
        }
        Ok(self.git_top_level.clone().expect("set above"))
    }

    /// `process_file(filename)`: counts a commit for the file's current
    /// name. The first commit seen, the latest, gives the date.
    fn process_file(&mut self, filename: &str) {
        let current = self.renames.current(filename).to_string();
        let date = self.date.clone();
        self.stats
            .entry(current)
            .or_insert(Stats { count: 0, date })
            .count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader() -> LogReader {
        LogReader {
            git_root: "/nonexistent-git-root".to_string(),
            current_directory: "/elsewhere".to_string(),
            date: None,
            stats: HashMap::new(),
            renames: Renames::default(),
            git_top_level: None,
        }
    }

    /// `Churn.new` with `Git.git` stubbed to return `git_log` (the git log
    /// of churn_test.rb).
    fn churn_from_log(git_log: &str) -> Churn {
        let mut reader = reader();
        for line in git_log.split('\n').filter(|line| !line.is_empty()) {
            reader.process_line(line).unwrap();
        }
        Churn {
            git_root: reader.git_root,
            stats: reader.stats,
        }
    }

    const GIT_LOG: &str = "\
date:\t2020-06-29 03:03:03 -0500
C051\tROADMAP.md\tROADMAP.extend.md

date:\t2020-01-31 08:01:07 -0500
M\tCHANGELOG.md
M\trubycritic.gemspec

date:\t2020-01-27 19:42:04 +0000
M\tCHANGELOG.md
M\tlib/rubycritic/version.rb

date:\t2020-01-22 09:51:16 +0000
M\tCHANGELOG.md
M\trubycritic.gemspec

date:\t2019-12-30 10:46:58 +0000
M\tCHANGELOG.md
M\tlib/rubycritic/version.rb

date:\t2019-12-30 19:11:09 +0900
M\tCHANGELOG.md
M\tlib/rubycritic/source_control_systems/git.rb
M\ttest/lib/rubycritic/commands/compare_test.rb
M\ttest/lib/rubycritic/source_control_systems/git_test.rb

date:\t2014-03-19 18:17:28 +0000
M\tlib/rubycritic/report_generators/base_generator.rb
A\tlib/rubycritic/report_generators/index_generator.rb
M\tlib/rubycritic/report_generators/reporter.rb
A\tlib/rubycritic/report_generators/templates/index.html.erb
M\tlib/rubycritic/report_generators/templates/layouts/application.html.erb

date:\t2014-03-19 18:07:59 +0000
M\tlib/rubycritic.rb
A\tlib/rubycritic/report_generators/base_generator.rb
M\tlib/rubycritic/report_generators/file_generator.rb
M\tlib/rubycritic/report_generators/line_generator.rb
R081\tlib/rubycritic/report_generators/report_generator.rb\tlib/rubycritic/report_generators/reporter.rb

date:\t2014-03-19 17:23:21 +0000
M\tlib/rubycritic/report_generators/file_generator.rb
M\tlib/rubycritic/report_generators/line_generator.rb
M\tlib/rubycritic/report_generators/report_generator.rb

date:\t2014-03-18 23:02:01 +0000
M\tlib/rubycritic.rb
M\tlib/rubycritic/cli.rb
A\tlib/rubycritic/report_generators/assets/stylesheets/application.css
A\tlib/rubycritic/report_generators/file_generator.rb
A\tlib/rubycritic/report_generators/line_generator.rb
A\tlib/rubycritic/report_generators/report_generator.rb
A\tlib/rubycritic/report_generators/templates/file.html.erb
A\tlib/rubycritic/report_generators/templates/layouts/application.html.erb
A\tlib/rubycritic/report_generators/templates/line.html.erb
A\tlib/rubycritic/report_generators/templates/smelly_line.html.erb
";

    #[test]
    fn counts_the_commits_of_a_file_that_does_not_change_name() {
        assert_eq!(churn_from_log(GIT_LOG).stats("CHANGELOG.md").count, 5);
    }

    #[test]
    fn counts_the_commits_including_the_old_name_of_a_renamed_file() {
        assert_eq!(
            churn_from_log(GIT_LOG)
                .stats("lib/rubycritic/report_generators/reporter.rb")
                .count,
            4
        );
    }

    #[test]
    fn counts_no_commits_for_an_uncommitted_file() {
        assert_eq!(churn_from_log(GIT_LOG).stats("non_existent_file").count, 0);
    }

    #[test]
    fn the_date_of_last_commit_is_the_latest_commit_containing_the_file() {
        assert_eq!(
            churn_from_log(GIT_LOG)
                .stats("lib/rubycritic/report_generators/reporter.rb")
                .date
                .as_deref(),
            Some("2014-03-19 18:17:28 +0000")
        );
    }

    #[test]
    fn an_uncommitted_file_has_no_date_of_last_commit() {
        assert_eq!(
            churn_from_log(GIT_LOG).stats("non_existent_file").date,
            None
        );
    }

    #[test]
    fn churn_after_is_passed_to_git_log() {
        assert_eq!(
            git_log_command("/repo", Some("2015-01-01"), "/repo"),
            "log --all --date=iso --follow --format='format:date:%x09%ad' --name-status --after='2015-01-01' ."
        );
    }

    #[test]
    fn a_log_after_the_churn_after_date_counts_one_revision() {
        let churn = churn_from_log(
            "date:\t2020-09-04 05:24:07 -0300\nM\tCHANGELOG.md\n\ndate:\t2020-09-03 20:30:50 -0400\nM\tlib/rubycritic/version.rb\n",
        );
        assert_eq!(churn.stats("CHANGELOG.md").count, 1);
    }

    #[test]
    fn each_path_gets_its_own_git_log_relative_to_the_git_root() {
        assert_eq!(
            git_log_command("/repo", None, "/repo/lib/rubycritic/commands"),
            "log --all --date=iso --follow --format='format:date:%x09%ad' --name-status lib/rubycritic/commands"
        );
        assert_eq!(
            git_log_command("/repo", None, "/elsewhere/lib/rubycritic/generators"),
            "log --all --date=iso --follow --format='format:date:%x09%ad' --name-status /elsewhere/lib/rubycritic/generators"
        );
    }

    #[test]
    fn renames_count_toward_the_current_name() {
        let mut reader = reader();
        for line in [
            "date:\t2024-03-01 10:00:00 +0000",
            "M\tlib/new.rb",
            "date:\t2024-02-01 10:00:00 +0000",
            "R100\tlib/old.rb\tlib/new.rb",
            "date:\t2024-01-01 10:00:00 +0000",
            "A\tlib/old.rb",
        ] {
            reader.process_line(line).unwrap();
        }
        assert_eq!(
            reader.stats.get("lib/new.rb"),
            Some(&Stats {
                count: 3,
                date: Some("2024-03-01 10:00:00 +0000".to_string())
            })
        );
    }
}
