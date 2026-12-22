//! What OpenSpec itself says of a standing change, from the JSON that its
//! commands print.

use crate::tasks::Found;
use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

type Ask<'a> = &'a dyn Fn(&[&str]) -> Result<Value, String>;

/// Whether OpenSpec reads the change's planning complete.
pub fn planned(ask: Ask, name: &str) -> Result<bool, String> {
    ask(&["status", "--change", name, "--json"])?
        .get("isPlanningComplete")
        .and_then(Value::as_bool)
        .ok_or_else(|| format!("openspec status --change {name} gave no isPlanningComplete"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Apply {
    tasks: Vec<ApplyTask>,
    #[serde(default)]
    unavailable_tracking_files: Vec<Unavailable>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApplyTask {
    description: String,
    done: bool,
    source_path: PathBuf,
    line: usize,
}

#[derive(Deserialize)]
struct Unavailable {
    path: String,
    reason: String,
}

/// The change's tasks, from each file that its schema tracks them in.
pub fn tasks(ask: Ask, name: &str) -> Result<Vec<Found>, String> {
    let answer = ask(&["instructions", "apply", "--change", name, "--json"])?;
    let apply: Apply = serde_json::from_value(answer).map_err(|error| {
        format!("openspec instructions apply --change {name} gave tasks of another form: {error}")
    })?;
    if let Some(file) = apply.unavailable_tracking_files.first() {
        return Err(format!(
            "openspec could not read the tasks in {}: {}",
            file.path, file.reason
        ));
    }
    Ok(apply
        .tasks
        .into_iter()
        .map(|task| Found {
            file: task.source_path,
            line: task.line,
            text: task.description,
            complete: task.done,
        })
        .collect())
}

/// Runs the `openspec` on `PATH`, the one the repository pins, in `tree`,
/// and gives the JSON it prints. It sends no telemetry and looks for no
/// update, so a read reaches no network.
pub fn ask(tree: &Path, arguments: &[&str]) -> Result<Value, String> {
    let output = Command::new("openspec")
        .args(arguments)
        .current_dir(tree)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("openspec could not run: {error}"))?;
    let answer = serde_json::from_slice::<Value>(&output.stdout);
    let command = format!("openspec {}", arguments.join(" "));
    match answer {
        Ok(answer) if output.status.success() => Ok(answer),
        Ok(answer) => Err(format!("{command}: {}", refusal(&answer))),
        Err(_) => Err(format!(
            "{command} gave no JSON: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
    }
}

/// OpenSpec's own words for why it refused.
fn refusal(answer: &Value) -> String {
    answer
        .pointer("/status/0/message")
        .and_then(Value::as_str)
        .map_or_else(|| answer.to_string(), str::to_string)
}
