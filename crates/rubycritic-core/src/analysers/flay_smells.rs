//! `Analyser::FlaySmells`: duplicated code.

use std::collections::HashMap;

use flay_core::Flay;

use super::{end_progress, helpers, print_progress};
use crate::configuration::Configuration;
use crate::core::{AnalysedModulesCollection, Analyser, Location, Smell, SmellStatus};
use crate::error::Result;

pub struct FlaySmells {
    /// `paths_to_analysed_modules`: each path's module (the last one, when
    /// a path is analysed twice).
    module_indexes: HashMap<String, usize>,
    flay: Flay,
}

impl FlaySmells {
    /// `FlaySmells.new(analysed_modules)`: runs Flay over the modules'
    /// paths.
    pub fn new(
        analysed_modules: &AnalysedModulesCollection,
        configuration: &Configuration,
    ) -> Result<Self> {
        let mut module_indexes = HashMap::new();
        let mut paths: Vec<String> = Vec::new();
        for (index, analysed_module) in analysed_modules.iter().enumerate() {
            if module_indexes
                .insert(analysed_module.path().to_string(), index)
                .is_none()
            {
                paths.push(analysed_module.path().to_string());
            }
        }
        let flay = helpers::flay::new(&paths, configuration)?;
        Ok(FlaySmells {
            module_indexes,
            flay,
        })
    }

    /// `run`: a smell in each file of each duplication, and the nodes'
    /// mass added to their files' duplication.
    pub fn run(&self, analysed_modules: &mut AnalysedModulesCollection) {
        for duplication in duplications(&self.flay) {
            for file in &duplication.files {
                analysed_modules.modules[self.module_indexes[*file]]
                    .smells
                    .push(duplication.smell.clone());
            }
            for node in &duplication.nodes {
                analysed_modules.modules[self.module_indexes[node.file]].duplication +=
                    node.mass as i64;
            }
            print_progress();
        }
        end_progress();
    }
}

/// One bucket of `Flay#hashes`: its nodes, the files they are in (in the
/// order of their first node), and the smell each of those files gets.
pub struct Duplication<'a> {
    pub nodes: Vec<flay_core::NodeInfo<'a>>,
    pub files: Vec<&'a str>,
    pub smell: Smell,
}

/// The duplications of an analysed `Flay`, in the order of its hashes.
pub fn duplications(flay: &Flay) -> impl Iterator<Item = Duplication<'_>> {
    flay.hashes().iter().map(|(structural_hash, nodes)| {
        let nodes: Vec<_> = nodes.iter().map(|node| flay.node(*node)).collect();
        let mut files: Vec<&str> = Vec::new();
        for node in &nodes {
            if !files.contains(&node.file) {
                files.push(node.file);
            }
        }
        let smell = create_smell(flay, *structural_hash, &nodes);
        Duplication {
            nodes,
            files,
            smell,
        }
    })
}

fn create_smell(flay: &Flay, structural_hash: u32, nodes: &[flay_core::NodeInfo]) -> Smell {
    let mass = flay.masses()[&structural_hash] as i64;
    let mut locations: Vec<Location> = nodes
        .iter()
        .map(|node| Location::new(node.file, i64::from(node.line)))
        .collect();
    locations.sort();
    Smell {
        context: similarity(flay, structural_hash).to_string(),
        cost: mass / 25,
        locations,
        message: format!("found in {} nodes", nodes.len()),
        score: Some(mass),
        status: SmellStatus::New,
        smell_type: "DuplicateCode".to_string(),
        analyser: Analyser::Flay,
    }
}

fn similarity(flay: &Flay, structural_hash: u32) -> &'static str {
    if flay
        .identical()
        .get(&structural_hash)
        .copied()
        .unwrap_or(false)
    {
        "Identical code"
    } else {
        "Similar code"
    }
}
