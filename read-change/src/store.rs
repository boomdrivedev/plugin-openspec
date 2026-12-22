//! An OpenSpec store: a repository of its own, registered on one machine,
//! that keeps the changes of the repositories that name it. Its changes
//! are not in the revision, so no fact of one can be read here.

use crate::yaml;
use std::path::{Path, PathBuf};

const MARK: &str = ".openspec-store/store.yaml";

/// Refuses a tree whose changes a store keeps, naming the store. A tree
/// that plans for itself, by a `specs` or a `changes` folder that is no
/// store, keeps its own changes whatever store its configuration names, as
/// OpenSpec reads it.
pub fn refuse(tree: &Path) -> Result<(), String> {
    let openspec = tree.join("openspec");
    let changes = openspec.join("changes");
    let specs = openspec.join("specs");
    if changes.join(MARK).is_file() {
        return Err(marked(&changes)?);
    }
    if changes.is_dir() || (specs.is_dir() && !specs.join(MARK).is_file()) {
        return Ok(());
    }
    if let Some(store) = named(&openspec)? {
        return Err(kept(&store));
    }
    if specs.is_dir() {
        return Err(marked(&specs)?);
    }
    Ok(())
}

fn kept(store: &str) -> String {
    format!("the OpenSpec store '{store}' keeps this repository's changes, outside the revision")
}

/// The refusal for a folder that is itself a store's.
fn marked(folder: &Path) -> Result<String, String> {
    let mark = folder.join(MARK);
    let read = yaml::read(&mark)?.unwrap_or_default();
    match yaml::text(&read, &["id"]) {
        Some(id) => Ok(kept(id)),
        None => Err(format!("{} names no store", yaml::shown(&mark))),
    }
}

/// The store that the tree's configuration names.
fn named(openspec: &Path) -> Result<Option<String>, String> {
    let path = configuration(openspec);
    let Some(read) = yaml::read(&path)? else {
        return Ok(None);
    };
    match read.get("store") {
        None => Ok(None),
        Some(store) => match store.as_str() {
            Some(store) => Ok(Some(store.to_string())),
            None => Err(format!(
                "the store that {} names is not a store's id",
                yaml::shown(&path)
            )),
        },
    }
}

/// OpenSpec's configuration: `config.yaml`, else `config.yml`.
pub fn configuration(openspec: &Path) -> PathBuf {
    let first = openspec.join("config.yaml");
    if first.exists() {
        first
    } else {
        openspec.join("config.yml")
    }
}
