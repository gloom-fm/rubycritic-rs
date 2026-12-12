//! `Command::Utils::BuildNumberFile`: counts the builds in
//! `root/build_number.txt`.

use std::path::Path;

use crate::error::{Error, Result};

/// `BuildNumberFile.new.update_build_number`: the number in the file plus
/// one, written back.
pub fn update_build_number(root: &str) -> Result<i64> {
    std::fs::create_dir_all(root).map_err(|error| Error::io(&error, "rb_dir_s_mkdir", root))?;
    let location = format!("{root}/build_number.txt");
    let text = if Path::new(&location).exists() {
        std::fs::read(&location).map_err(|error| Error::io(&error, "rb_sysopen", &location))?
    } else {
        Vec::new()
    };
    let build_number = crate::ruby_string::to_i(&String::from_utf8_lossy(&text)) + 1;
    // `file.rewind; file.write(build_number)`: the number overwrites the
    // start of the file without truncating it.
    let written = build_number.to_string();
    let mut contents = text;
    if contents.len() < written.len() {
        contents.resize(written.len(), 0);
    }
    contents[..written.len()].copy_from_slice(written.as_bytes());
    std::fs::write(&location, contents)
        .map_err(|error| Error::io(&error, "rb_sysopen", &location))?;
    Ok(build_number)
}
