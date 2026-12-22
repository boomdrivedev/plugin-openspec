//! Tasks and the groups their headings make.

use crate::{Group, Task};
use std::path::{Path, PathBuf};

/// A task as it was found: where it is, its text and whether it is
/// complete.
#[derive(Debug, PartialEq, Eq)]
pub struct Found {
    pub file: PathBuf,
    /// The task's line in the file, the first being 1.
    pub line: usize,
    pub text: String,
    pub complete: bool,
}

/// Each task in the group of the last `## <number>. <title>` heading above
/// its line, with each such heading of the tasks' files a group, in order.
/// The tasks above a file's first heading are a group of their own, so
/// that a stage that works one group at a time leaves none out. `found`
/// holds each file's tasks together, in the file's order.
pub fn grouped(found: Vec<Found>) -> Result<(Vec<Group>, Vec<Task>), String> {
    let mut groups = vec![];
    let mut tasks = vec![];
    for in_file in found.chunk_by(|one, next| one.file == next.file) {
        let headings = headings(&text(&in_file[0].file)?);
        let first = groups.len();
        let above = |line: usize| headings.iter().filter(|(at, _)| *at < line).count();
        let loose = usize::from(in_file.iter().any(|task| above(task.line) == 0));
        groups.extend(std::iter::repeat_n(Group::default(), loose));
        groups.extend(headings.iter().map(|(_, group)| group.clone()));
        tasks.extend(in_file.iter().map(|task| Task {
            text: task.text.clone(),
            complete: task.complete,
            group: first + (above(task.line) + loose).saturating_sub(1),
        }));
    }
    Ok((groups, tasks))
}

pub fn text(file: &Path) -> Result<String, String> {
    std::fs::read_to_string(file)
        .map_err(|error| format!("{} could not be read: {error}", crate::yaml::shown(file)))
}

/// Each `## <number>. <title>` heading, by its line.
fn headings(text: &str) -> Vec<(usize, Group)> {
    text.split('\n')
        .enumerate()
        .filter_map(|(index, line)| Some((index + 1, heading(line)?)))
        .collect()
}

fn heading(line: &str) -> Option<Group> {
    let (number, title) = line.strip_prefix("## ")?.trim_start().split_once('.')?;
    let numbered = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
    let titled = title.starts_with(char::is_whitespace) && !title.trim().is_empty();
    (numbered && titled).then(|| Group {
        number: Some(number.to_string()),
        title: Some(title.trim().to_string()),
    })
}

/// The text of a task's line and whether it is complete, as OpenSpec 1.14
/// reads the line: any list marker, then a box of at most one mark, of
/// which only `x` and `X` say complete. A box that opens a link, such as
/// `[1](./one)`, is no task, and a task with no text is left out, as
/// `openspec instructions apply` leaves it out.
pub fn checkbox(line: &str) -> Option<(String, bool)> {
    let line = line.trim_start();
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let rest = match digits {
        0 => line.strip_prefix(['-', '*', '+'])?,
        1..=9 => line[digits..].strip_prefix(['.', ')'])?,
        _ => return None,
    };
    let (inside, text) = rest.trim_start().strip_prefix('[')?.split_once(']')?;
    let mark = inside.trim();
    let blank = mark.is_empty() && !inside.is_empty();
    if mark.encode_utf16().count() > 1 || (text.starts_with(['(', '[']) && !blank) {
        return None;
    }
    let text = text.trim();
    (!text.is_empty()).then(|| (text.to_string(), mark.eq_ignore_ascii_case("x")))
}
