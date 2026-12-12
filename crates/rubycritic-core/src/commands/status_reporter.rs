//! `Command::StatusReporter`: the score message and exit status.

use reek_core::yaml::Value;

use crate::configuration::undefined_method;
use crate::error::Result;
use crate::ruby_float::{float_to_s, round};

/// `SUCCESS`.
pub const SUCCESS: i32 = 0;
/// `SCORE_BELOW_MINIMUM`.
pub const SCORE_BELOW_MINIMUM: i32 = 1;

#[derive(Clone, Debug)]
pub struct StatusReporter {
    /// `options[:minimum_score]`, as given.
    minimum_score: Value,
    pub status: i32,
    pub status_message: Option<String>,
    pub score: Option<f64>,
}

impl StatusReporter {
    pub fn new(minimum_score: Value) -> Self {
        StatusReporter {
            minimum_score,
            status: SUCCESS,
            status_message: None,
            score: None,
        }
    }

    /// `score=`: rounds the score and sets the status and message.
    pub fn set_score(&mut self, input_score: f64) -> Result<()> {
        let score = round(input_score, 2);
        self.score = Some(score);
        self.status = if score >= self.minimum_score_to_f()? {
            SUCCESS
        } else {
            SCORE_BELOW_MINIMUM
        };
        self.status_message = Some(match self.status {
            SUCCESS => format!("Score: {}", float_to_s(score)),
            _ => format!(
                "Score ({}) is below the minimum {}",
                float_to_s(score),
                self.minimum_score.to_s()
            ),
        });
        Ok(())
    }

    /// `@options[:minimum_score].to_f`.
    fn minimum_score_to_f(&self) -> Result<f64> {
        match &self.minimum_score {
            Value::Nil => Ok(0.0),
            Value::Int(value) => Ok(*value as f64),
            Value::Float(value) => Ok(*value),
            Value::Str(text) => Ok(crate::ruby_string::to_f(text)),
            other => Err(undefined_method("to_f", other)),
        }
    }
}
