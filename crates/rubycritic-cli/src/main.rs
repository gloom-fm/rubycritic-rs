//! `bin/rubycritic`: `exit RubyCritic::Cli::Application.new(ARGV).execute`.

fn main() {
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let posixly_correct = std::env::var_os("POSIXLY_CORRECT").is_some();
    std::process::exit(rubycritic_core::cli::application::execute(
        argv,
        posixly_correct,
    ));
}
