//! `RubyCritic::Flog`: Flog with the options RubyCritic uses
//! (`all: true, continue: true, methods: true`).

use std::path::Path;

use flog_core::{
    handle_syntax_error, score_file, score_source, FileOutcome, FileResult, FlogException, SyntaxErrorException,
};

use crate::configuration::Configuration;
use crate::error::{Error, Result};

/// The class name `FlogRs` gives Flog's syntax errors.
const SYNTAX_ERROR_CLASS: &str = "FlogRs::SyntaxError";

/// `Flog.new`, which checks the engine.
pub struct Flog {
    flog: flog_core::Flog,
    ruby_version: String,
    /// The scores a method's rounded score is compared against.
    high_score: i64,
    very_high_score: i64,
}

impl Flog {
    pub fn new(configuration: &Configuration) -> Result<Self> {
        let (high_score, very_high_score) = configuration.smell_settings.engines().flog();
        Ok(Flog {
            flog: flog_core::Flog::new(),
            ruby_version: configuration.ruby_version.clone(),
            high_score,
            very_high_score,
        })
    }

    /// The score at which a method becomes a `HighComplexity` smell.
    pub fn high_score(&self) -> i64 {
        self.high_score
    }

    /// The score at which it becomes a `VeryHighComplexity` one.
    pub fn very_high_score(&self) -> i64 {
        self.very_high_score
    }

    pub fn reset(&mut self) {
        self.flog.reset();
    }

    /// `flog(path)`: an unreadable file is skipped; a file that does not
    /// parse is skipped with Flog's warnings (the binary has no Ruby
    /// backtrace to print after them).
    pub fn flog(&mut self, path: &str) -> Result<()> {
        if is_readable(path) {
            let result = score_file(path, true, &self.ruby_version);
            match &result.outcome {
                FileOutcome::Scored | FileOutcome::Unreadable => self.flog.merge(&result),
                FileOutcome::SyntaxError { message, looks_like_erb } => {
                    let inspect = format!("#<{SYNTAX_ERROR_CLASS}: {message}>");
                    let exception = SyntaxErrorException {
                        path,
                        message,
                        class_name: SYNTAX_ERROR_CLASS,
                        inspect: &inspect,
                        backtrace: &[],
                    };
                    let looks_like_erb = *looks_like_erb || inspect.contains("<%") || inspect.contains("%>");
                    let handling = handle_syntax_error(&exception, looks_like_erb, false, true);
                    for warning in &handling.warnings {
                        eprintln!("{warning}");
                    }
                }
                FileOutcome::Raised(exception) => return Err(self.merge_raised(&result, exception)),
            }
        }
        self.flog.calculate_total_scores();
        Ok(())
    }

    /// `flog(path)` on source in memory, without reading the file. Returns
    /// `false`, with nothing merged and no warnings printed, when the source
    /// does not parse.
    pub fn flog_source(&mut self, path: &str, source: &[u8]) -> Result<bool> {
        let result = score_source(source, path, true, &self.ruby_version);
        match &result.outcome {
            FileOutcome::Scored | FileOutcome::Unreadable => self.flog.merge(&result),
            FileOutcome::SyntaxError { .. } => return Ok(false),
            FileOutcome::Raised(exception) => return Err(self.merge_raised(&result, exception)),
        }
        self.flog.calculate_total_scores();
        Ok(true)
    }

    /// The points Flog added before it raised are kept, and the exception
    /// is raised.
    fn merge_raised(&mut self, result: &FileResult, exception: &FlogException) -> Error {
        self.flog.merge(result);
        Error::exception(exception.class, exception.message.clone())
    }

    /// `each_by_score`: labels and scores from the highest score down.
    pub fn each_by_score(&self) -> Vec<(&str, f64)> {
        self.flog.each_by_score(None)
    }

    pub fn method_locations(&self) -> &indexmap::IndexMap<String, String> {
        self.flog.method_locations()
    }

    pub fn total_score(&self) -> f64 {
        self.flog.total_score()
    }
}

/// `File.readable?(path)`.
fn is_readable(path: &str) -> bool {
    let Ok(path) = std::ffi::CString::new(Path::new(path).as_os_str().as_encoded_bytes()) else {
        return false;
    };
    unsafe { libc::access(path.as_ptr(), libc::R_OK) == 0 }
}
