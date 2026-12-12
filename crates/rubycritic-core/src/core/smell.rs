use std::hash::{Hash, Hasher};

use super::Location;
use crate::ruby_json::Json;

/// `Smell::FLAY_DOCS_URL`.
pub const FLAY_DOCS_URL: &str = "http://docs.seattlerb.org/flay/";
/// `Smell::FLOG_DOCS_URL`.
pub const FLOG_DOCS_URL: &str = "http://docs.seattlerb.org/flog/";

/// The `analyser` that found a smell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Analyser {
    Flay,
    Flog,
    Reek,
}

impl Analyser {
    /// The name `.rubycritic.yml` and `# rubycritic:disable` comments give
    /// the analyser.
    pub fn name(self) -> &'static str {
        match self {
            Analyser::Flay => "Flay",
            Analyser::Flog => "Flog",
            Analyser::Reek => "Reek",
        }
    }
}

/// `status`: whether the smell was in the snapshot of the previous run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmellStatus {
    New,
    Old,
}

impl SmellStatus {
    /// The Symbol's name.
    pub fn name(self) -> &'static str {
        match self {
            SmellStatus::New => "new",
            SmellStatus::Old => "old",
        }
    }
}

/// `Smell`.
#[derive(Clone, Debug)]
pub struct Smell {
    pub context: String,
    pub cost: i64,
    pub locations: Vec<Location>,
    pub message: String,
    /// Flay's mass or Flog's rounded score; nil for Reek.
    pub score: Option<i64>,
    pub status: SmellStatus,
    /// `type`.
    pub smell_type: String,
    pub analyser: Analyser,
}

impl Smell {
    /// `at_location?(location)`.
    pub fn at_location(&self, location: &Location) -> bool {
        self.locations.contains(location)
    }

    /// `multiple_locations?`.
    pub fn multiple_locations(&self) -> bool {
        self.locations.len() > 1
    }

    /// `to_s`: `"(type) context message"`.
    pub fn to_s(&self) -> String {
        format!("({}) {} {}", self.smell_type, self.context, self.message)
    }

    /// `to_h`, as JSON.
    pub fn to_json(&self) -> Json {
        Json::Object(vec![
            ("context".to_string(), Json::from(self.context.as_str())),
            ("cost".to_string(), Json::Integer(self.cost)),
            (
                "locations".to_string(),
                Json::Array(self.locations.iter().map(Location::to_json).collect()),
            ),
            ("message".to_string(), Json::from(self.message.as_str())),
            ("score".to_string(), Json::from(self.score)),
            ("status".to_string(), Json::from(self.status.name())),
            ("type".to_string(), Json::from(self.smell_type.as_str())),
        ])
    }

    /// `doc_url`.
    pub fn doc_url(&self) -> String {
        match self.analyser {
            Analyser::Reek => {
                format!(
                    "https://github.com/troessner/reek/blob/master/docs/{}.md",
                    dasherized(&self.smell_type)
                )
            }
            Analyser::Flay => FLAY_DOCS_URL.to_string(),
            Analyser::Flog => FLOG_DOCS_URL.to_string(),
        }
    }

    /// `state`, which `==`, `eql?` and `hash` compare.
    fn state(&self) -> (&str, &str, Option<i64>, &str) {
        (&self.context, &self.message, self.score, &self.smell_type)
    }
}

/// `type.gsub(/(?<!^)([A-Z])/, '-\1')`: a `-` before each capital letter
/// that does not start a line.
fn dasherized(smell_type: &str) -> String {
    let mut out = String::with_capacity(smell_type.len() + 4);
    let mut previous: Option<char> = None;
    for c in smell_type.chars() {
        if c.is_ascii_uppercase() && previous.is_some_and(|previous| previous != '\n') {
            out.push('-');
        }
        out.push(c);
        previous = Some(c);
    }
    out
}

impl PartialEq for Smell {
    fn eq(&self, other: &Self) -> bool {
        self.state() == other.state()
    }
}

impl Eq for Smell {}

impl Hash for Smell {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.state().hash(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reek_docs_are_dasherized() {
        assert_eq!(dasherized("UtilityFunction"), "Utility-Function");
        assert_eq!(dasherized("TooManyStatements"), "Too-Many-Statements");
        assert_eq!(dasherized("A"), "A");
    }
}
