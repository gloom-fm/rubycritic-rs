//! `analysers::run` with a `.rubycritic.yml` that turns smells off and
//! `# rubycritic:disable` comments, on copies of `test/samples/flay` in a
//! temporary directory. The samples share one `DuplicateCode` smell, at
//! `lib/smelly.rb:2`, `lib/smelly2.rb:2` and `lib/smelly2.rb:9`.

mod analysers_common;

use std::path::Path;

use analysers_common::{lock_process_state, project_path, TempDir, WorkingDirectory};
use rubycritic_core::cli::options;
use rubycritic_core::configuration::Configuration;
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection, Analyser, Smell};
use rubycritic_core::source_control_systems::SourceControlSystem;

/// `test/samples/flay/smelly.rb` with the `DuplicateCode` smell disabled on
/// its line.
const SMELLY_WITH_DISABLE_COMMENT: &str = "\
class Ramsay
  def flay(parts) # rubycritic:disable Flay/DuplicateCode
    parts -= 1
    parts -= 2
    parts -= 3
    parts -= 4
  end
end
";

/// `analysers::run` on `lib`, holding the two samples, in a temporary
/// directory with `rubycritic_yml` as `.rubycritic.yml` when given, and
/// `smelly` in place of `lib/smelly.rb`'s text when given.
fn analyse(
    name: &str,
    rubycritic_yml: Option<&str>,
    smelly: Option<&str>,
) -> AnalysedModulesCollection {
    let _lock = lock_process_state();
    let directory = TempDir::new(name);
    std::fs::create_dir_all(directory.path.join("lib")).unwrap();
    for sample in ["smelly.rb", "smelly2.rb"] {
        std::fs::copy(
            project_path().join("test/samples/flay").join(sample),
            directory.path.join("lib").join(sample),
        )
        .unwrap();
    }
    if let Some(smelly) = smelly {
        std::fs::write(directory.path.join("lib/smelly.rb"), smelly).unwrap();
    }
    if let Some(rubycritic_yml) = rubycritic_yml {
        std::fs::write(directory.path.join(".rubycritic.yml"), rubycritic_yml).unwrap();
    }
    let _working_directory = WorkingDirectory::change_to(&directory.path);

    let options = options::parse(Vec::new(), false, Path::new(".rubycritic.yml")).unwrap();
    let mut configuration = Configuration::set(&options, &directory.path).unwrap();
    configuration.source_control_system = Some(SourceControlSystem::Double);
    rubycritic_core::analysers::run(&["lib".to_string()], &mut configuration).unwrap()
}

fn module<'a>(analysed_modules: &'a AnalysedModulesCollection, path: &str) -> &'a AnalysedModule {
    analysed_modules
        .modules
        .iter()
        .find(|analysed_module| analysed_module.pathname == path)
        .unwrap()
}

fn duplicate_code(analysed_module: &AnalysedModule) -> Option<&Smell> {
    analysed_module
        .smells
        .iter()
        .find(|smell| smell.analyser == Analyser::Flay)
}

#[test]
fn a_flay_smell_disabled_in_one_of_its_files_stays_in_the_other() {
    let analysed_modules = analyse(
        "smell-settings-flay-comment",
        None,
        Some(SMELLY_WITH_DISABLE_COMMENT),
    );

    assert!(duplicate_code(module(&analysed_modules, "lib/smelly.rb")).is_none());
    let smell = duplicate_code(module(&analysed_modules, "lib/smelly2.rb")).unwrap();
    let lines: Vec<(&str, i64)> = smell
        .locations
        .iter()
        .map(|location| (location.pathname.as_str(), location.line))
        .collect();
    assert_eq!(
        lines,
        [
            ("lib/smelly.rb", 2),
            ("lib/smelly2.rb", 2),
            ("lib/smelly2.rb", 9)
        ]
    );
}

#[test]
fn a_disabled_flay_smell_lowers_cost_and_leaves_duplication_alone() {
    let enabled = analyse("smell-settings-flay-enabled", None, None);
    let disabled = analyse(
        "smell-settings-flay-disabled",
        Some("Flay/DuplicateCode:\n  Enabled: false\n"),
        None,
    );

    for path in ["lib/smelly.rb", "lib/smelly2.rb"] {
        let with_smell = module(&enabled, path);
        let without_smell = module(&disabled, path);
        let smell_cost = duplicate_code(with_smell).unwrap().cost as f64;

        assert!(smell_cost > 0.0, "{path}");
        assert!(duplicate_code(without_smell).is_none(), "{path}");
        assert_eq!(
            without_smell.cost(),
            with_smell.cost() - smell_cost,
            "{path}"
        );
        assert_eq!(without_smell.duplication, with_smell.duplication, "{path}");
        assert!(without_smell.duplication > 0, "{path}");
    }
}
