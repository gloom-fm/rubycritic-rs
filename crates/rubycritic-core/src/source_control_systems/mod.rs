//! `SourceControlSystem`: churn and commit dates from version control.

pub mod git;
pub mod mercurial;
pub mod perforce;
pub mod shell;

use crate::error::Result;
pub use git::Git;
pub use perforce::Perforce;

/// `SourceControlSystem::Base` and its subclasses.
#[derive(Debug)]
pub enum SourceControlSystem {
    Git(Git),
    Mercurial,
    Perforce(Perforce),
    /// `SourceControlSystem::Double`: no version control.
    Double,
}

/// The systems `Base.create` tries, in the order they register.
const SYSTEM_NAMES: [&str; 3] = ["Git", "Mercurial", "Perforce"];

impl SourceControlSystem {
    /// `Base.create`: the first supported system, or `Double` after saying
    /// churn will not be calculated.
    pub fn create(paths: &[String], churn_after: Option<&str>) -> Result<Self> {
        if git::supported(paths)? {
            return Ok(SourceControlSystem::Git(Git::new(paths, churn_after)));
        }
        if mercurial::supported()? {
            return Ok(SourceControlSystem::Mercurial);
        }
        if perforce::supported()? {
            return Ok(SourceControlSystem::Perforce(Perforce::default()));
        }
        println!(
            "RubyCritic can provide more feedback if you use a {} repository. Churn will not be calculated.",
            connected_system_names()
        );
        Ok(SourceControlSystem::Double)
    }

    /// `revisions_count(path)`.
    pub fn revisions_count(&mut self, path: &str) -> Result<i64> {
        match self {
            SourceControlSystem::Git(git) => git.revisions_count(path),
            SourceControlSystem::Mercurial => mercurial::revisions_count(path),
            SourceControlSystem::Perforce(perforce) => perforce.revisions_count(path),
            SourceControlSystem::Double => Ok(0),
        }
    }

    /// `date_of_last_commit(path)`.
    pub fn date_of_last_commit(&mut self, path: &str) -> Result<Option<String>> {
        match self {
            SourceControlSystem::Git(git) => git.date_of_last_commit(path),
            SourceControlSystem::Mercurial => mercurial::date_of_last_commit(path).map(Some),
            SourceControlSystem::Perforce(perforce) => perforce.date_of_last_commit(path).map(Some),
            SourceControlSystem::Double => Ok(None),
        }
    }

    /// `revision?`: whether snapshots are kept for this revision.
    pub fn revision(&mut self) -> Result<bool> {
        match self {
            SourceControlSystem::Git(_) => git::revision(),
            SourceControlSystem::Perforce(perforce) => perforce.revision(),
            SourceControlSystem::Mercurial | SourceControlSystem::Double => Ok(false),
        }
    }

    /// `head_reference`. Only `Git` and `Perforce` have one, and only they
    /// answer `revision?` with `true`.
    pub fn head_reference(&mut self) -> Result<Option<String>> {
        match self {
            SourceControlSystem::Git(_) => git::head_reference().map(|output| output.0),
            SourceControlSystem::Perforce(perforce) => perforce.head_reference(),
            SourceControlSystem::Mercurial | SourceControlSystem::Double => {
                unreachable!("head_reference is only asked for after revision? is true")
            }
        }
    }
}

/// `Base.connected_system_names`.
fn connected_system_names() -> String {
    let (last, others) = SYSTEM_NAMES.split_last().expect("there are systems");
    format!("{} or {last}", others.join(", "))
}
