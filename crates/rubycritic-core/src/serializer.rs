//! `Serializer`: the snapshot `RevisionComparator` compares smells with.
//!
//! The Ruby version writes Marshal files. The binary writes JSON instead,
//! under a different file name (see `revision_comparator`), and refuses any
//! file that is not one of its own.

use std::path::Path;

use serde_json::{json, Value};

use crate::core::{Analyser, Smell, SmellStatus};
use crate::error::{Error, Result};

/// Marks a snapshot the binary wrote.
const FORMAT: &str = "rubycritic-rs snapshot";
const FORMAT_VERSION: i64 = 1;

/// `Serializer.new(file).load`: the smells in the snapshot, with the
/// values `Smell#==` compares (`context`, `message`, `score`, `type`).
pub fn load(file: &Path) -> Result<Vec<Smell>> {
    let display = file.to_string_lossy();
    let text =
        std::fs::read_to_string(file).map_err(|error| Error::io(&error, "rb_sysopen", &display))?;
    let not_a_snapshot = || {
        Error::exception(
            "TypeError",
            format!("{display} is not a rubycritic-rs snapshot"),
        )
    };
    let snapshot: Value = serde_json::from_str(&text).map_err(|_| not_a_snapshot())?;
    if snapshot["format"] != FORMAT || snapshot["version"] != FORMAT_VERSION {
        return Err(not_a_snapshot());
    }
    let smells = snapshot["smells"].as_array().ok_or_else(not_a_snapshot)?;
    smells
        .iter()
        .map(|smell| {
            let text = |key: &str| {
                smell[key]
                    .as_str()
                    .map(str::to_string)
                    .ok_or_else(not_a_snapshot)
            };
            Ok(Smell {
                context: text("context")?,
                cost: 0,
                locations: Vec::new(),
                message: text("message")?,
                score: smell["score"].as_i64(),
                status: SmellStatus::New,
                smell_type: text("type")?,
                analyser: Analyser::Reek,
            })
        })
        .collect()
}

/// `Serializer.new(file).dump(smells)`: creates the file's directory.
pub fn dump(file: &Path, smells: &[&Smell]) -> Result<()> {
    let display = file.to_string_lossy();
    if let Some(directory) = file.parent() {
        std::fs::create_dir_all(directory)
            .map_err(|error| Error::io(&error, "rb_dir_s_mkdir", &display))?;
    }
    let smells: Vec<Value> = smells
        .iter()
        .map(|smell| {
            json!({ "context": smell.context, "message": smell.message, "score": smell.score, "type": smell.smell_type })
        })
        .collect();
    let snapshot = json!({ "format": FORMAT, "version": FORMAT_VERSION, "smells": smells });
    std::fs::write(file, snapshot.to_string())
        .map_err(|error| Error::io(&error, "rb_sysopen", &display))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smells_round_trip() {
        let file =
            std::env::temp_dir().join(format!("rubycritic-snapshot-{}/a/b", std::process::id()));
        let smell = Smell {
            context: "A#b".to_string(),
            cost: 3,
            locations: Vec::new(),
            message: "has \"quotes\"".to_string(),
            score: Some(40),
            status: SmellStatus::Old,
            smell_type: "HighComplexity".to_string(),
            analyser: Analyser::Flog,
        };
        dump(&file, &[&smell]).unwrap();
        assert_eq!(load(&file).unwrap(), vec![smell]);
        std::fs::write(&file, b"\x04\x08[\x00").unwrap();
        assert!(load(&file).is_err());
    }
}
