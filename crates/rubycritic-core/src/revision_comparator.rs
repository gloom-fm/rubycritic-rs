//! `RevisionComparator`: marks the smells that were in the snapshot of the
//! current revision as `old`.

use std::path::Path;

use crate::configuration::Configuration;
use crate::core::{AnalysedModulesCollection, Smell};
use crate::error::{Error, Result};
use crate::ruby_file::file_join;
use crate::{serializer, smells_status_setter, VERSION};

/// `SNAPSHOTS_DIR_NAME`.
pub const SNAPSHOTS_DIR_NAME: &str = "snapshots";

/// `RevisionComparator.new(paths).statuses = analysed_modules_now`: only
/// under a version control system with a current revision, and only when
/// its snapshot exists.
pub fn set_statuses(
    paths: &[String],
    analysed_modules_now: &mut AnalysedModulesCollection,
    configuration: &mut Configuration,
) -> Result<()> {
    let source_control_system = configuration
        .source_control_system
        .as_mut()
        .expect("Command::Default sets the source control system");
    if !source_control_system.revision()? {
        return Ok(());
    }
    let head_reference = source_control_system.head_reference()?.ok_or_else(|| {
        Error::exception("TypeError", "no implicit conversion of nil into String")
    })?;
    let file = revision_file(&configuration.root, paths, &head_reference);
    if !Path::new(&file).is_file() {
        return Ok(());
    }
    let smells_before = serializer::load(Path::new(&file))?;
    let mut smells_now: Vec<&mut Smell> = analysed_modules_now
        .iter_mut()
        .flat_map(|analysed_module| analysed_module.smells.iter_mut())
        .collect();
    smells_status_setter::set(&smells_before, &mut smells_now);
    Ok(())
}

/// `revision_file`: under `root/snapshots/VERSION/`, a directory named for
/// the paths, and a file named for the revision. Ruby names the directory
/// with the MD5 of `Marshal.dump(paths)`; the binary uses the CRC-32 of the
/// paths, so it never finds a snapshot the Ruby version wrote.
fn revision_file(root: &str, paths: &[String], head_reference: &str) -> String {
    let paths_digest = format!("{:08x}", crc32fast::hash(paths.join("\0").as_bytes()));
    [SNAPSHOTS_DIR_NAME, VERSION, &paths_digest, head_reference]
        .iter()
        .fold(root.to_string(), |path, component| {
            file_join(&path, component)
        })
}
