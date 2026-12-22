//! One OpenSpec change's facts, as flume's change seam asks for them
//! (the-change-seam-reads-a-change-at-a-revision-and-writes-nothing).
//!
//! A standing change's planning and tasks are OpenSpec's own answers
//! (a-changes-planning-is-complete-as-openspec-reads-it,
//! plugin-openspecs-change-reader-takes-the-tasks-from-openspecs-apply-instructions).
//! The code here is for what OpenSpec leaves out: the archive, an archived
//! change's tasks, and the group each task is in.

mod archive;
pub mod openspec;
mod store;
mod tasks;
mod yaml;

use serde::Serialize;
use serde_json::Value;
use std::path::Path;

/// One change's facts at the revision the tree holds.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Facts {
    /// Whether the change stands, not only in the archive.
    pub exists: bool,
    pub planned: bool,
    pub archived: bool,
    /// The groups, in the order of the files that hold them.
    pub groups: Vec<Group>,
    pub tasks: Vec<Task>,
}

/// A group of tasks: a `## <number>. <title>` heading's, or with neither
/// the tasks above a file's first such heading.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Group {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Task {
    pub text: String,
    pub complete: bool,
    /// Where the task's group is in the groups.
    pub group: usize,
}

/// The facts of the change `name` in `tree`, or why they cannot be read.
/// `ask` runs `openspec` with the arguments it is given and gives the JSON
/// it prints. It is asked only of a change that stands, since OpenSpec
/// reads no other.
pub fn read(
    tree: &Path,
    name: &str,
    ask: &dyn Fn(&[&str]) -> Result<Value, String>,
) -> Result<Facts, String> {
    check_name(name)?;
    store::refuse(tree)?;
    let exists = tree.join("openspec/changes").join(name).is_dir();
    let archived = archive::newest(tree, name)?;
    let (planned, found) = if exists {
        (openspec::planned(ask, name)?, openspec::tasks(ask, name)?)
    } else if let Some(folder) = &archived {
        (true, archive::tasks(tree, folder)?)
    } else {
        (false, vec![])
    };
    let (groups, tasks) = tasks::grouped(found)?;
    Ok(Facts {
        exists,
        planned,
        archived: archived.is_some(),
        groups,
        tasks,
    })
}

/// Refuses a name that OpenSpec looks up no change by, before it is part
/// of a path.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.starts_with(['.', '-']) || name.contains(['/', '\\', '\0']) {
        return Err(format!("'{name}' cannot name an OpenSpec change"));
    }
    if name == "archive" {
        return Err("'archive' is OpenSpec's folder of archived changes, not a change".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
