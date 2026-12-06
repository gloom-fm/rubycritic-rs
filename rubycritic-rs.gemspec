# frozen_string_literal: true

require_relative 'lib/rubycritic/version'

Gem::Specification.new do |spec|
  spec.name = 'rubycritic-rs'
  spec.version = RubyCritic::VERSION
  spec.summary = "RubyCritic #{RubyCritic::RUBYCRITIC_COMPAT}'s Ruby code quality report, computed in Rust"
  spec.description = <<~TEXT
    A port of RubyCritic to Rust: the rubycritic command and the rubycritic-lsp
    language server, built on the flay-rs, flog-rs and reek-rs engines.
  TEXT
  spec.authors = ['Eric Burns']
  spec.homepage = 'https://gloom.fm'
  spec.license = 'MIT'
  spec.required_ruby_version = '>= 3.3'

  # bin/rubycritic, bin/rubycritic-lsp and RakeTask run the binaries that
  # ext/rubycritic/extconf.rb builds with Cargo when the gem is installed,
  # fetching the engine crates pinned by Cargo.lock.
  spec.files = Dir[
    'lib/**/*.rb',
    'bin/*',
    'ext/rubycritic/extconf.rb',
    'crates/*/Cargo.toml', 'crates/*/src/**/*', 'crates/rubycritic-core/assets/**/*',
    'Cargo.toml', 'Cargo.lock',
    'README.md', 'DIVERGENCES.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md'
  ].select { |path| File.file?(path) }
  spec.bindir = 'bin'
  spec.executables = %w[rubycritic rubycritic-lsp]
  spec.require_paths = ['lib']
  spec.extensions = ['ext/rubycritic/extconf.rb']

  spec.metadata['source_code_uri'] = 'https://github.com/gloom-fm/rubycritic-rs'
  spec.metadata['bug_tracker_uri'] = 'https://github.com/gloom-fm/rubycritic-rs/issues'
  spec.metadata['rubygems_mfa_required'] = 'true'
end
