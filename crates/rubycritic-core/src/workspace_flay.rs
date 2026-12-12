//! Flay across the workspace's files, kept up to date as files are saved,
//! for an editor. The files and their order are those `analysers::run`
//! gives Flay, so after each save every file's Flay smells and duplication
//! are the CLI's.
//!
//! `Flay` cannot drop one file's nodes: `analyze` deletes the buckets with
//! one node (a later version of a file can match them), its files are
//! numbered by position, and the order of its hashes, which is the order of
//! the smells, follows the order the files were processed in. So each
//! update processes every stored `ParsedFile` again into a new `Flay`, and
//! parses only the files that are new or saved.
//!
//! Nothing here prints to stdout. Flay's warnings go to stderr, as in the
//! CLI.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use flay_core::process::{
    handler_for, parse_files, process_sexp_message, skip_reason, skip_warnings,
    unknown_file_type_warning, Handler, SkipReason, PROCESS_FUZZY_MESSAGE,
};
use flay_core::{Flay, ParsedFile};

use crate::analysers::flay_smells::duplications;
use crate::analysers::helpers::flay::{flay_options, DEFAULT_IGNORE};
use crate::analysers::{source_locator_options, source_locator_without_excluded_files};
use crate::configuration::Configuration;
use crate::core::Smell;
use crate::error::{Error, Result};
use crate::path_expander;
use crate::smell_settings::SmellSettings;
use crate::source_locator::SourceLocatorOptions;

/// What Flay gives one file: its smells, in the order `FlaySmells#run`
/// adds them, and the total mass of its duplicated nodes.
#[derive(Clone, Debug, Default)]
pub struct FlayResult {
    pub smells: Vec<Smell>,
    pub duplication: i64,
}

impl FlayResult {
    /// Whether the diagnostics and rating built from the two would be the
    /// same. `Smell#==` does not compare locations, so they are compared
    /// here too.
    fn same_as(&self, other: &FlayResult) -> bool {
        self.duplication == other.duplication
            && self.smells.len() == other.smells.len()
            && self
                .smells
                .iter()
                .zip(&other.smells)
                .all(|(smell, other_smell)| {
                    smell == other_smell && smell.locations == other_smell.locations
                })
    }
}

/// The workspace's files as Flay last parsed them, and Flay's results.
pub struct WorkspaceFlay {
    paths: Vec<String>,
    ruby_version: String,
    source_locator_options: SourceLocatorOptions,
    smell_settings: SmellSettings,
    /// The files Flay processes, in order, each with its parse (`None`
    /// for the files Flay skips without parsing, such as `.sexp`).
    parsed_files: Vec<(String, Option<ParsedFile>)>,
    results: HashMap<String, FlayResult>,
}

impl WorkspaceFlay {
    /// Parses every file under `configuration.paths` that Flay would
    /// process, then runs Flay over them.
    pub fn new(configuration: &Configuration) -> Result<Self> {
        let mut workspace_flay = WorkspaceFlay {
            paths: configuration.paths.clone(),
            ruby_version: configuration.ruby_version.clone(),
            source_locator_options: source_locator_options(configuration),
            smell_settings: configuration.smell_settings.clone(),
            parsed_files: Vec::new(),
            results: HashMap::new(),
        };
        workspace_flay.update(None)?;
        Ok(workspace_flay)
    }

    /// The Flay smells and duplication of the file at `path` (as
    /// `SourceLocator` gives it), empty when Flay found none.
    pub fn result(&self, path: &str) -> FlayResult {
        self.results.get(path).cloned().unwrap_or_default()
    }

    /// After `saved_path` was saved: lists the files again, parses the
    /// saved file and the files not parsed before from disk, and runs Flay
    /// again. Returns the paths whose `FlayResult` changed.
    pub fn save(&mut self, saved_path: &str) -> Result<Vec<String>> {
        self.update(Some(saved_path))
    }

    fn update(&mut self, saved_path: Option<&str>) -> Result<Vec<String>> {
        let files = self.flay_files()?;
        let mut stored: HashMap<String, Option<ParsedFile>> = self.parsed_files.drain(..).collect();
        let to_parse: Vec<String> = files
            .iter()
            .filter(|file| Some(file.as_str()) == saved_path || !stored.contains_key(*file))
            .cloned()
            .collect();
        let mut parsed = self.parse(&to_parse)?;
        self.parsed_files = files
            .into_iter()
            .map(|file| {
                let parsed_file = match parsed.remove(&file) {
                    Some(parsed_file) => parsed_file,
                    None => stored.remove(&file).expect("parsed before"),
                };
                (file, parsed_file)
            })
            .collect();

        let results = self.analyse();
        let mut paths: HashSet<&String> = results.keys().collect();
        paths.extend(self.results.keys());
        let empty = FlayResult::default();
        let changed = paths
            .into_iter()
            .filter(|path| {
                !results
                    .get(*path)
                    .unwrap_or(&empty)
                    .same_as(self.results.get(*path).unwrap_or(&empty))
            })
            .cloned()
            .collect();
        self.results = results;
        Ok(changed)
    }

    /// The paths `FlaySmells.new` gives Flay: the modules' paths, each
    /// once, without the files `.flayignore` lists. The files
    /// `AllSmells: Exclude` lists have no module, so they are not among them.
    fn flay_files(&self) -> Result<Vec<String>> {
        let source_locator = source_locator_without_excluded_files(
            &self.paths,
            &self.source_locator_options,
            &self.smell_settings,
        )?;
        let mut seen = HashSet::new();
        let paths: Vec<String> = source_locator
            .pathnames()
            .iter()
            .filter(|path| seen.insert(path.as_str()))
            .cloned()
            .collect();
        path_expander::filter_files(paths, Path::new(DEFAULT_IGNORE))
            .map_err(|error| Error::io(&error, "rb_sysopen", DEFAULT_IGNORE))
    }

    /// Parses the files as `Flay#process` does, in parallel, printing the
    /// warnings it gives for them.
    fn parse(&self, paths: &[String]) -> Result<HashMap<String, Option<ParsedFile>>> {
        let handlers: Vec<_> = paths.iter().map(|path| handler_for(path, false)).collect();
        let kinds: Vec<Handler> = handlers.iter().map(|handler| handler.handler).collect();
        let filtered_files = parse_files(paths, &kinds, &self.ruby_version, &[])
            .map_err(|error| Error::exception("ThreadError", error.to_string()))?;
        let mut parsed = HashMap::new();
        for ((path, handler), filtered_file) in paths.iter().zip(&handlers).zip(filtered_files) {
            if handler.handler == Handler::Unknown {
                eprintln!("{}", unknown_file_type_warning(&handler.extension));
            }
            if let Some(reason) = skip_reason(handler.handler, filtered_file.as_ref()) {
                let message = match reason {
                    SkipReason::ProcessSexp => process_sexp_message(&self.ruby_version),
                    SkipReason::ProcessFuzzy => PROCESS_FUZZY_MESSAGE.to_string(),
                    SkipReason::Unreadable(message) | SkipReason::SyntaxError(message) => {
                        message.to_string()
                    }
                    SkipReason::Raised(exception) => exception.message.clone(),
                };
                for warning in skip_warnings(path, &message) {
                    eprintln!("{warning}");
                }
            }
            parsed.insert(
                path.clone(),
                filtered_file.map(|filtered_file| filtered_file.parsed),
            );
        }
        Ok(parsed)
    }

    /// Runs Flay over the stored parses, in order, and adds up each
    /// file's smells and duplication as `FlaySmells#run` does.
    fn analyse(&self) -> HashMap<String, FlayResult> {
        let mut flay = Flay::new();
        let options = flay_options(&self.smell_settings);
        for parsed_file in self
            .parsed_files
            .iter()
            .filter_map(|(_, parsed_file)| parsed_file.clone())
        {
            flay.process_parsed(parsed_file, options);
        }
        flay.analyze(false);

        let mut results: HashMap<String, FlayResult> = HashMap::new();
        for duplication in duplications(&flay) {
            for file in &duplication.files {
                results
                    .entry(file.to_string())
                    .or_default()
                    .smells
                    .push(duplication.smell.clone());
            }
            for node in &duplication.nodes {
                results
                    .entry(node.file.to_string())
                    .or_default()
                    .duplication += node.mass as i64;
            }
        }
        results
    }
}
