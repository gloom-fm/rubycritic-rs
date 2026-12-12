//! A module's rating as an LSP code lens.

use lsp_types::{CodeLens, Command, Position, Range};
use rubycritic_core::core::AnalysedModule;
use rubycritic_core::ruby_float::float_to_s;

/// One lens on the first line, e.g.
/// `Rating: C  (cost 5.84, complexity 96.0, duplication 50)`. Floats are
/// printed as Ruby prints them, as in the HTML report and `report.json`.
/// Its `data` is `{"rating": "C"}`, so an editor can color the lens by
/// rating without reading the title.
pub fn rating_lens(analysed_module: &AnalysedModule) -> CodeLens {
    let rating = analysed_module.rating().letter();
    let title = format!(
        "Rating: {}  (cost {}, complexity {}, duplication {})",
        rating,
        float_to_s(analysed_module.cost()),
        float_to_s(analysed_module.complexity),
        analysed_module.duplication,
    );
    CodeLens {
        range: Range::new(Position::new(0, 0), Position::new(0, 0)),
        // The server does not resolve lenses, so the lens carries its
        // title in a command. The server has no command to run.
        command: Some(Command {
            title,
            command: String::new(),
            arguments: None,
        }),
        data: Some(serde_json::json!({ "rating": rating })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_has_the_rating_cost_complexity_and_duplication_and_the_data_has_the_rating() {
        let analysed_module = AnalysedModule {
            complexity: 96.0,
            duplication: 50,
            ..AnalysedModule::new("lib/foo.rb")
        };

        let lens = rating_lens(&analysed_module);

        assert_eq!(
            lens.range,
            Range::new(Position::new(0, 0), Position::new(0, 0))
        );
        assert_eq!(
            lens.command.unwrap().title,
            "Rating: B  (cost 3.84, complexity 96.0, duplication 50)"
        );
        assert_eq!(lens.data, Some(serde_json::json!({ "rating": "B" })));
    }
}
