//! RubyCritic: the analysers, reports and command line of the `rubycritic`
//! binary.

pub use flay_core;
pub use flog_core;
pub use reek_core;

pub mod analysers;
pub mod analysis_summary;
pub mod browser;
pub mod buffer_analysis;
pub mod cli;
pub mod colorize;
pub mod commands;
pub mod comments;
pub mod configuration;
pub mod core;
pub mod disable_comments;
pub mod disabled_smells;
pub mod error;
pub mod generators;
pub mod path_expander;
pub mod reporter;
pub mod revision_comparator;
pub mod ruby_file;
pub mod ruby_float;
pub mod ruby_json;
pub mod ruby_json_parse;
pub mod ruby_sort;
pub mod ruby_string;
pub mod ruby_version;
pub mod serializer;
pub mod smell_settings;
pub mod smells_status_setter;
pub mod source_control_systems;
pub mod source_locator;
pub mod workspace_flay;

/// `RubyCritic::VERSION`.
pub const VERSION: &str = "5.0.0";
