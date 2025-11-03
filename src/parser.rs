//! purpose: read and understand cargo.toml and cargo.lock files
//! params: none, this is a module
//! args: none
//! raise: none
//! returns: parser functions

use anyhow::{Context, Result};
use cargo_metadata::{Metadata, MetadataCommand, Package, PackageId};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// purpose: holds all the info about a project's dependencies
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone)]
pub struct ProjectMetadata {
    pub metadata: Metadata,
    pub root_packages: Vec<PackageId>,
}

impl ProjectMetadata {
    /// purpose: load metadata for a rust project
    /// params: path -> where the project lives
    /// args: none
    /// raise: error if path isn't a cargo project or cargo fails
    /// returns: metadata about all the dependencies
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();

        let metadata = MetadataCommand::new()
            .manifest_path(path.join("Cargo.toml"))
            .exec()
            .with_context(|| {
                format!(
                    "failed to load cargo metadata from {}. make sure this is a cargo project!",
                    path.display()
                )
            })?;

        // find root packages (workspace members)
        let root_packages: Vec<PackageId> = metadata.workspace_members.clone();

        Ok(Self {
            metadata,
            root_packages,
        })
    }

    /// purpose: get a specific package by its id
    /// params: id -> the package id to look up
    /// args: none
    /// raise: none if not found
    /// returns: the package if we have it
    pub fn get_package(&self, id: &PackageId) -> Option<&Package> {
        self.metadata.packages.iter().find(|p| &p.id == id)
    }

    /// purpose: check if a package is one of our workspace members
    /// params: id -> the package id to check
    /// args: none
    /// raise: none
    /// returns: true if it's a root package we own
    pub fn is_root_package(&self, id: &PackageId) -> bool {
        self.root_packages.contains(id)
    }

    /// purpose: get all unique crate names (ignoring version)
    /// params: none
    /// args: none
    /// raise: none
    /// returns: set of all crate names
    pub fn unique_crate_names(&self) -> HashSet<String> {
        self.metadata
            .packages
            .iter()
            .map(|p| p.name.clone())
            .collect()
    }

    /// purpose: find crates that appear multiple times with different versions
    /// params: none
    /// args: none
    /// raise: none
    /// returns: map of crate name to all versions used
    pub fn find_duplicates(&self) -> HashMap<String, Vec<String>> {
        let mut name_to_versions: HashMap<String, Vec<String>> = HashMap::new();

        for package in &self.metadata.packages {
            // skip workspace members
            if self.is_root_package(&package.id) {
                continue;
            }

            name_to_versions
                .entry(package.name.clone())
                .or_default()
                .push(package.version.to_string());
        }

        // keep only duplicates
        name_to_versions.retain(|_, versions| {
            versions.sort();
            versions.dedup();
            versions.len() > 1
        });

        name_to_versions
    }

    /// purpose: check if cargo.lock exists in the project
    /// params: none
    /// args: none
    /// raise: none
    /// returns: true if cargo.lock is there
    pub fn has_lockfile(&self) -> bool {
        self.metadata.workspace_root.join("Cargo.lock").exists()
    }

    /// purpose: get resolved dependencies for a package
    /// params: id -> the package id to get dependencies for
    /// args: none
    /// raise: none
    /// returns: list of package ids that this package depends on
    pub fn get_dependencies(&self, id: &PackageId) -> Vec<PackageId> {
        if let Some(resolve) = &self.metadata.resolve {
            if let Some(node) = resolve.nodes.iter().find(|n| &n.id == id) {
                return node.deps.iter().map(|d| d.pkg.clone()).collect();
            }
        }
        vec![]
    }
}
