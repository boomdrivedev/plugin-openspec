//! The archive, which OpenSpec writes and never reads.

use crate::tasks::{checkbox, text, Found};
use crate::{store, yaml};
use globset::GlobBuilder;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The file that holds the tasks where no schema of the tree names
/// another, as OpenSpec's own schema has it.
const TASKS: &str = "tasks.md";

/// The change's folder in the archive, the newest where there are several.
pub fn newest(tree: &Path, name: &str) -> Result<Option<PathBuf>, String> {
    let archive = tree.join("openspec/changes/archive");
    let mut held: Vec<String> = entries(&archive)?
        .into_iter()
        .filter(|entry| entry.is_dir())
        .filter_map(|entry| Some(entry.file_name()?.to_str()?.to_string()))
        .filter(|folder| holds(folder, name))
        .collect();
    held.sort();
    Ok(held.pop().map(|folder| archive.join(folder)))
}

/// Whether OpenSpec archives the change `name` as `folder`: as
/// `<date>-<name>`, or as its own name where that starts with a date.
pub fn holds(folder: &str, name: &str) -> bool {
    match undated(folder) {
        Some(rest) => rest == name || folder == name,
        None => false,
    }
}

/// What follows the `YYYY-MM-DD-` that `folder` starts with.
fn undated(folder: &str) -> Option<&str> {
    let (date, rest) = folder.split_at_checked(11)?;
    date.bytes()
        .enumerate()
        .all(|(at, byte)| match at {
            4 | 7 | 10 => byte == b'-',
            _ => byte.is_ascii_digit(),
        })
        .then_some(rest)
}

/// The archived change's tasks, from each file that its schema tracks them
/// in.
pub fn tasks(tree: &Path, folder: &Path) -> Result<Vec<Found>, String> {
    let tracked = tracked(tree, folder)?;
    let pattern = GlobBuilder::new(&tracked)
        .literal_separator(true)
        .build()
        .map_err(|error| format!("a schema tracks its tasks in '{tracked}': {error}"))?
        .compile_matcher();
    let mut files = vec![];
    walk(folder, &mut files)?;
    files.retain(|file| {
        file.strip_prefix(folder)
            .is_ok_and(|file| pattern.is_match(file))
    });
    files.sort();
    let mut tasks = vec![];
    for file in files {
        for (index, line) in text(&file)?.split('\n').enumerate() {
            if let Some((text, complete)) = checkbox(line) {
                tasks.push(Found {
                    file: file.clone(),
                    line: index + 1,
                    text,
                    complete,
                });
            }
        }
    }
    Ok(tasks)
}

/// The file, or the pattern of files, that the change's schema tracks its
/// tasks in. The change names its schema, else the configuration does. A
/// schema that the tree does not hold is OpenSpec's own or the user's, and
/// is read as tracking `tasks.md`, as OpenSpec's own does.
fn tracked(tree: &Path, folder: &Path) -> Result<String, String> {
    let openspec = tree.join("openspec");
    for names_schema in [
        folder.join(".openspec.yaml"),
        store::configuration(&openspec),
    ] {
        let read = yaml::read(&names_schema)?.unwrap_or_default();
        let Some(schema) = yaml::text(&read, &["schema"]) else {
            continue;
        };
        let schema = openspec.join("schemas").join(schema).join("schema.yaml");
        let schema = yaml::read(&schema)?.unwrap_or_default();
        return Ok(yaml::text(&schema, &["apply", "tracks"])
            .unwrap_or(TASKS)
            .to_string());
    }
    Ok(TASKS.to_string())
}

fn walk(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in entries(folder)? {
        if entry.is_symlink() {
            continue;
        }
        if entry.is_dir() {
            walk(&entry, files)?;
        } else {
            files.push(entry);
        }
    }
    Ok(())
}

/// The paths a folder holds, none where there is no such folder.
fn entries(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let unread = |error| format!("{} could not be read: {error}", yaml::shown(folder));
    match std::fs::read_dir(folder) {
        Ok(entries) => entries
            .map(|entry| entry.map(|entry| entry.path()).map_err(unread))
            .collect(),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(vec![]),
        Err(error) => Err(unread(error)),
    }
}
