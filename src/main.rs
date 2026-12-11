#![doc = include_str!("../README.md")]

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::btree_map::Entry;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;

use argh::FromArgs;
use cargo_metadata::MetadataCommand;
use cargo_metadata::Node;
use cargo_metadata::PackageId;
use log::trace;
use rayon::iter::ParallelIterator as _;
use rayon::slice::ParallelSlice as _;

use crate::lockfile::Lockfile;
use crate::lockfile::Package;
use crate::manifest::WorkspaceManifest;

mod lockfile;
mod manifest;

/// compute a deterministic hash for a local rust crate
#[derive(FromArgs)]
struct CliArgs {
    /// path to the workspace Cargo.toml file
    #[argh(option)]
    workspace_path: PathBuf,
    /// the binary crate for which to create a hash
    #[argh(option)]
    bin_manifest: String,
    /// do not update the Cargo.lock file, erroring if it does not exist or is not up to date
    #[argh(switch)]
    locked: bool,
}

fn main() {
    simple_logger::SimpleLogger::new()
        .with_level(log::LevelFilter::Info)
        .env()
        .init()
        .unwrap();

    let CliArgs {
        workspace_path,
        bin_manifest,
        locked,
    } = argh::from_env();

    let manifest_str = std::fs::read_to_string(workspace_path.join("Cargo.toml")).unwrap();
    let lockfile_str = std::fs::read_to_string(workspace_path.join("Cargo.lock")).unwrap();
    let bin_manifest_str = std::fs::read_to_string(bin_manifest).unwrap();
    let workspace_manifest: manifest::WorkspaceManifest = toml::from_str(&manifest_str).unwrap();
    let bin_manifest: manifest::PackageManifest = toml::from_str(&bin_manifest_str).unwrap();
    let lockfile: lockfile::Lockfile = toml::from_str(&lockfile_str).unwrap();
    assert_eq!(lockfile.version, 4);
    //dbg!(manifest);
    dbg!(&lockfile);
    //dbg!(&bin_manifest);

    let mut root_binary_candidates = lockfile.packages.0[&bin_manifest.package.name]
        .iter()
        .filter(|l| l.version == bin_manifest.package.version && l.source.is_none());
    let root_binary_lock = root_binary_candidates.next().unwrap();
    if root_binary_candidates.next().is_some() {
        panic!("found multiple packages matching root binary");
    }

    for dependency in &bin_manifest.dependencies.0 {
        //
    }
}

fn visit_package(package: &Package, workspace: &WorkspaceManifest, lockfile: &Lockfile) {
    //
}
