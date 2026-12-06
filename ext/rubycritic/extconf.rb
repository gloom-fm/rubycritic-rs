# frozen_string_literal: true

# Writes the Makefile RubyGems runs when it installs the gem. `make` builds
# the rubycritic binary (crates/rubycritic-cli) and the rubycritic-lsp binary
# (crates/rubycritic-lsp) with Cargo, `make install` copies them to bin/
# under the gem's extension directory, where RubyCritic::Binary.path finds
# them, and `make clean` removes Cargo's target directory.

require 'rbconfig'

cargo = ENV.fetch('CARGO', 'cargo')
unless system(cargo, '--version', out: File::NULL, err: File::NULL)
  abort "rubycritic-rs: `#{cargo}` did not run. Installing rubycritic-rs builds the rubycritic " \
        'and rubycritic-lsp binaries from source and needs Rust 1.88 or later (https://rustup.rs), or set CARGO.'
end

gem_root = File.expand_path('../..', __dir__)
binaries = %w[rubycritic rubycritic-lsp].map { |name| "#{name}#{RbConfig::CONFIG['EXEEXT']}" }

File.write('Makefile', <<~MAKEFILE)
  CARGO = #{cargo}
  MANIFEST = #{gem_root}/Cargo.toml
  TARGET_DIR = target
  BINARIES = #{binaries.join(' ')}
  sitearchdir = .

  all:
  \t$(CARGO) build --release --locked --package rubycritic-cli --package rubycritic-lsp --manifest-path "$(MANIFEST)" --target-dir "$(TARGET_DIR)"

  install: all
  \tmkdir -p "$(DESTDIR)$(sitearchdir)/bin"
  \tfor binary in $(BINARIES); do cp "$(TARGET_DIR)/release/$$binary" "$(DESTDIR)$(sitearchdir)/bin/$$binary"; done

  clean:
  \trm -rf "$(TARGET_DIR)"

  .PHONY: all install clean
MAKEFILE
