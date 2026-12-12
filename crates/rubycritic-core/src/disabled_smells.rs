//! The smells `.rubycritic.yml` (see `smell_settings`) and the
//! `# rubycritic:disable` comments in a file (see `disable_comments`) turn
//! off in that file. Both `analysers::run` and `BufferAnalyser` drop them
//! from the file's module before its `cost` is computed.

use std::path::Path;

use crate::core::{AnalysedModule, Smell};
use crate::disable_comments::DisableComments;
use crate::error::{Error, Result};
use crate::smell_settings::SmellSettings;

/// The smells turned off in one file: the settings, and the lines the
/// file's comments disable.
pub struct DisabledSmells<'a> {
    smell_settings: &'a SmellSettings,
    /// The file's path as `SourceLocator` gives it, which is the path of
    /// its smells' locations.
    path: &'a str,
    /// The path `.rubycritic.yml`'s globs are matched against.
    path_from_root: String,
    disable_comments: DisableComments,
}

impl<'a> DisabledSmells<'a> {
    /// The smells turned off in the file at `path`, whose text is
    /// `source`. Raises for a `# rubycritic:` comment that
    /// `DisableComments::parse` rejects.
    pub fn new(smell_settings: &'a SmellSettings, path: &'a str, source: &[u8]) -> Result<Self> {
        Ok(DisabledSmells {
            smell_settings,
            path,
            path_from_root: path_from_root(path),
            disable_comments: DisableComments::parse(source, path)?,
        })
    }

    /// Whether `smell` is turned off in this file: `.rubycritic.yml`
    /// disables its name here, or the comments disable it on every one of
    /// its lines in this file.
    pub fn smell_disabled(&self, smell: &Smell) -> bool {
        self.smell_settings
            .smell_disabled(smell.analyser, &smell.smell_type, &self.path_from_root)
            || self.disable_comments.smell_disabled(smell, self.path)
    }
}

/// Drops from `analysed_module` the smells turned off in its file, whose
/// text is `source`.
pub fn drop_disabled_smells(
    analysed_module: &mut AnalysedModule,
    source: &[u8],
    smell_settings: &SmellSettings,
) -> Result<()> {
    let path = analysed_module.pathname.clone();
    let disabled_smells = DisabledSmells::new(smell_settings, &path, source)?;
    analysed_module
        .smells
        .retain(|smell| !disabled_smells.smell_disabled(smell));
    Ok(())
}

/// Drops from `analysed_module` the smells turned off in its file, reading
/// the file from disk.
pub fn drop_disabled_smells_in_file(
    analysed_module: &mut AnalysedModule,
    smell_settings: &SmellSettings,
) -> Result<()> {
    let source = std::fs::read(&analysed_module.pathname)
        .map_err(|error| Error::io(&error, "rb_sysopen", &analysed_module.pathname))?;
    drop_disabled_smells(analysed_module, &source, smell_settings)
}

/// Whether `AllSmells: Exclude` takes the file at `path` (as
/// `SourceLocator` gives it) out of the analysis.
pub fn file_excluded(smell_settings: &SmellSettings, path: &str) -> bool {
    smell_settings.file_excluded(&path_from_root(path))
}

/// `path` relative to the root, which is the current directory: an
/// absolute path under it loses that prefix. `SourceLocator` gives the
/// other paths already relative to it, or outside it.
fn path_from_root(path: &str) -> String {
    let Ok(root) = std::env::current_dir() else {
        return path.to_string();
    };
    match Path::new(path).strip_prefix(&root) {
        Ok(relative) => relative.to_string_lossy().into_owned(),
        Err(_) => path.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;
    use reek_core::yaml::{self, Value};

    use super::*;
    use crate::core::{Analyser, Location, SmellStatus};

    fn settings(text: &str) -> SmellSettings {
        let options = match yaml::load_with_key_text(text, false).unwrap() {
            Some(Value::Hash(options)) => options,
            None => IndexMap::new(),
            other => panic!("not a mapping: {other:?}"),
        };
        SmellSettings::parse(&options, "./.rubycritic.yml").unwrap()
    }

    fn smell(analyser: Analyser, smell_type: &str, locations: &[(&str, i64)]) -> Smell {
        Smell {
            context: "A#b".to_string(),
            cost: 0,
            locations: locations
                .iter()
                .map(|&(path, line)| Location::new(path, line))
                .collect(),
            message: String::new(),
            score: None,
            status: SmellStatus::New,
            smell_type: smell_type.to_string(),
            analyser,
        }
    }

    fn smell_types(analysed_module: &AnalysedModule) -> Vec<&str> {
        analysed_module
            .smells
            .iter()
            .map(|smell| smell.smell_type.as_str())
            .collect()
    }

    #[test]
    fn drops_the_smells_the_settings_or_the_comments_disable() {
        let mut analysed_module = AnalysedModule::new("lib/a.rb");
        analysed_module.smells = vec![
            smell(Analyser::Flog, "HighComplexity", &[("lib/a.rb", 1)]),
            smell(Analyser::Reek, "FeatureEnvy", &[("lib/a.rb", 2)]),
            smell(Analyser::Reek, "UtilityFunction", &[("lib/a.rb", 2)]),
            smell(Analyser::Reek, "TooManyStatements", &[("lib/a.rb", 3)]),
        ];
        let source = b"def a\nend # rubycritic:disable Reek/FeatureEnvy\nb\n";
        drop_disabled_smells(
            &mut analysed_module,
            source,
            &settings("Flog:\n  Enabled: false\n"),
        )
        .unwrap();
        assert_eq!(
            smell_types(&analysed_module),
            ["UtilityFunction", "TooManyStatements"]
        );
    }

    #[test]
    fn a_flay_smell_is_dropped_only_from_the_file_that_disables_it() {
        let duplicate_code = smell(
            Analyser::Flay,
            "DuplicateCode",
            &[("lib/a.rb", 1), ("lib/b.rb", 1)],
        );
        let mut a = AnalysedModule::new("lib/a.rb");
        a.smells = vec![duplicate_code.clone()];
        let mut b = AnalysedModule::new("lib/b.rb");
        b.smells = vec![duplicate_code];
        let no_settings = settings("");
        drop_disabled_smells(&mut a, b"x # rubycritic:disable Flay\n", &no_settings).unwrap();
        drop_disabled_smells(&mut b, b"x\n", &no_settings).unwrap();
        assert!(a.smells.is_empty());
        assert_eq!(smell_types(&b), ["DuplicateCode"]);
    }

    #[test]
    fn an_unknown_name_in_a_comment_raises() {
        let mut analysed_module = AnalysedModule::new("lib/a.rb");
        let result = drop_disabled_smells(
            &mut analysed_module,
            b"# rubycritic:disable Flg\n",
            &settings(""),
        );
        assert!(matches!(result, Err(Error::Exception { class, .. }) if class == "ArgumentError"));
    }

    #[test]
    fn globs_match_the_path_from_the_current_directory() {
        let excluded = settings("AllSmells:\n  Exclude: [\"lib/**/*\"]\n");
        let current_directory = std::env::current_dir().unwrap();
        let absolute = current_directory.join("lib/a.rb");
        assert!(file_excluded(&excluded, "lib/a.rb"));
        assert!(file_excluded(&excluded, &absolute.to_string_lossy()));
        assert!(!file_excluded(&excluded, "/elsewhere/lib/a.rb"));
    }
}
