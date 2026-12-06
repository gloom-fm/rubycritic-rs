# frozen_string_literal: true

require 'rbconfig'

module RubyCritic
  #
  # The native binaries: rubycritic (crates/rubycritic-cli), which
  # bin/rubycritic and RakeTask run, and rubycritic-lsp
  # (crates/rubycritic-lsp), which bin/rubycritic-lsp runs.
  #
  module Binary
    # The binary in the environment variable named after it
    # (RUBYCRITIC_BINARY, RUBYCRITIC_LSP_BINARY), or else the one
    # ext/rubycritic/extconf.rb built when the gem was installed, or else the
    # release build in this checkout's target directory. Aborts when there is
    # no executable file there.
    def self.path(name = 'rubycritic')
      variable = "#{name.upcase.tr('-', '_')}_BINARY"
      file_name = "#{name}#{RbConfig::CONFIG['EXEEXT']}"
      path = ENV.fetch(variable) { installed_path(file_name) || checkout_path(file_name) }
      return path if File.file?(path) && File.executable?(path)

      abort "#{name}: no binary at #{path}. Build it with `cargo build --release` " \
            "in #{File.expand_path('../..', __dir__)}, or set #{variable}."
    end

    # bin/ under the extension directory of the installed gem, when it holds
    # the binary. A checkout run through Bundler has no extension directory.
    def self.installed_path(file_name)
      spec = Gem.loaded_specs['rubycritic-rs']
      return unless spec

      path = File.join(spec.extension_dir, 'bin', file_name)
      path if File.file?(path)
    end

    def self.checkout_path(file_name)
      File.expand_path("../../target/release/#{file_name}", __dir__)
    end
  end
end
