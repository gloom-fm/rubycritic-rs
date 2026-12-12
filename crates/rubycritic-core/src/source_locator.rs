//! `SourceLocator`: the Ruby files under the paths given.

use std::cmp::Ordering;
use std::io::{self, BufRead};
use std::path::Path;

use crate::ruby_sort::ruby_qsort;

use crate::ruby_file::{cleanpath, extname, file_join, glob};

/// `SourceLocator::RUBY_FILES`: what a directory is searched for.
pub const RUBY_FILES: &str = "**/*.rb";
/// `SourceLocator::RUBY_SHEBANG`: a file whose first line has this is Ruby.
pub const RUBY_SHEBANG: &str = "#!/usr/bin/env ruby";

/// The settings `SourceLocator` reads from `Config`.
#[derive(Clone, Debug)]
pub struct SourceLocatorOptions {
    /// `Config.ruby_extensions`: extensions of the files given directly
    /// that are Ruby.
    pub ruby_extensions: Vec<String>,
    /// `Config.deduplicate_symlinks`.
    pub deduplicate_symlinks: bool,
}

/// `SourceLocator.new(paths)`: `pathnames` holds the `.rb` files under
/// each directory and each Ruby file given directly, in the order given.
#[derive(Clone, Debug)]
pub struct SourceLocator {
    pathnames: Vec<String>,
}

impl SourceLocator {
    pub fn new(paths: &[String], options: &SourceLocatorOptions) -> io::Result<Self> {
        let mut path_list: Vec<String> = Vec::new();
        for path in paths {
            if Path::new(path).is_dir() {
                path_list.extend(glob(&file_join(path, RUBY_FILES)));
            } else if Path::new(path).exists() && is_ruby_file(path, &options.ruby_extensions)? {
                path_list.push(path.clone());
            }
        }
        if options.deduplicate_symlinks {
            path_list = deduplicate_symlinks(path_list)?;
        }
        Ok(SourceLocator {
            pathnames: path_list.iter().map(|path| cleanpath(path)).collect(),
        })
    }

    /// `pathnames` (and `paths`, their strings).
    pub fn pathnames(&self) -> &[String] {
        &self.pathnames
    }

    /// Keeps only the pathnames for which `keep` is true, in order.
    pub fn retain(&mut self, keep: impl FnMut(&String) -> bool) {
        self.pathnames.retain(keep);
    }
}

/// `ruby_file?(path)`: a Ruby extension, or the shebang in the first line.
fn is_ruby_file(path: &str, ruby_extensions: &[String]) -> io::Result<bool> {
    if ruby_extensions
        .iter()
        .any(|extension| extension == extname(path))
    {
        return Ok(true);
    }
    let mut first_line = Vec::new();
    io::BufReader::new(std::fs::File::open(path)?).read_until(b'\n', &mut first_line)?;
    Ok(first_line
        .windows(RUBY_SHEBANG.len())
        .any(|window| window == RUBY_SHEBANG.as_bytes()))
}

/// `deduplicate_symlinks`: symbolic links sorted after the other files (by
/// Ruby's unstable `sort_by!`), then the first path for each real path.
fn deduplicate_symlinks(path_list: Vec<String>) -> io::Result<Vec<String>> {
    // `sort_by!` sorts [key, value] pairs, 16 bytes each.
    let mut keyed: Vec<(u64, usize)> = path_list
        .iter()
        .enumerate()
        .map(|(index, path)| {
            let is_symlink = std::fs::symlink_metadata(cleanpath(path))
                .is_ok_and(|metadata| metadata.file_type().is_symlink());
            (u64::from(is_symlink), index)
        })
        .collect();
    ruby_qsort(
        &mut keyed,
        |a: &(u64, usize), b: &(u64, usize)| -> Ordering { a.0.cmp(&b.0) },
    );

    let mut seen = std::collections::HashSet::new();
    let mut deduplicated = Vec::new();
    for (_, index) in keyed {
        let realpath = std::fs::canonicalize(&path_list[index])?;
        if seen.insert(realpath) {
            deduplicated.push(path_list[index].clone());
        }
    }
    Ok(deduplicated)
}
