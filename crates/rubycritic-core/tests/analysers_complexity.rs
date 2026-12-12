//! `test/lib/rubycritic/analysers/complexity_test.rb`.

mod analysers_common;

use analysers_common::{configuration, project_path};
use rubycritic_core::analysers::complexity::Complexity;
use rubycritic_core::core::{AnalysedModule, AnalysedModulesCollection};

#[test]
fn calculates_the_complexity_of_a_file() {
    let path = project_path().join("test/samples/flog/complex.rb");
    let mut analysed_modules = AnalysedModulesCollection {
        modules: vec![AnalysedModule::new(path.to_str().unwrap())],
    };

    Complexity::new(&configuration())
        .unwrap()
        .run(&mut analysed_modules)
        .unwrap();

    assert_eq!(analysed_modules.modules[0].complexity, 27.24);
}
