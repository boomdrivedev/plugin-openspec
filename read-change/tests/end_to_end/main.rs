//! read-change as flume runs it: the command that
//! `flume/change-reader.toml` declares, in a scratch folder that holds only
//! what the declaration names of a tree, with the pinned `openspec`. So a
//! file that OpenSpec reads and the declaration leaves out fails here.

use globset::GlobBuilder;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

#[derive(Deserialize)]
struct Declaration {
    reads: Vec<String>,
    stands: Vec<String>,
    command: Vec<String>,
}

type Files<'a> = &'a [(&'a str, &'a str)];

const TASKS: &str = "\
# Tasks

- [ ] 0.1 before any group

## 1. Parser

- [x] 1.1 the grammar
  - [X] 1.1.1 a task under a task
- [~] 1.2 half done
1. [ ] 1.3 numbered
- [1](./one) a link
- [ ]

## Notes

+ [ ] 1.4 under a heading with no number

## 2. Printer
";

/// OpenSpec's own schema's documents, with the planning complete.
fn planned<'a>(folder: &'a [String; 4]) -> Vec<(&'a str, &'a str)> {
    let [proposal, design, spec, tasks] = folder;
    vec![
        (proposal, "## Why\n\nA parser.\n"),
        (design, "## Context\n"),
        (spec, "## ADDED Requirements\n"),
        (tasks, TASKS),
    ]
}

fn documents(folder: &str) -> [String; 4] {
    [
        "proposal.md",
        "design.md",
        "specs/parser/spec.md",
        "tasks.md",
    ]
    .map(|file| format!("{folder}/{file}"))
}

fn declaration() -> Declaration {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../flume/change-reader.toml");
    toml::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
}

/// Runs the declared command for the change `parser` over `files`, and
/// proves that it leaves the folder it runs in as it was.
fn run(files: Files) -> Output {
    let declared = declaration();
    let named = |text: &String| text.replace("{name}", "parser");
    let scratch = TempDir::new().unwrap();
    let home = TempDir::new().unwrap();
    for (path, text) in files {
        let read = declared.reads.iter().map(named).any(|pattern| {
            let glob = GlobBuilder::new(&pattern).literal_separator(true).build();
            glob.unwrap().compile_matcher().is_match(path)
        });
        if read {
            let path = scratch.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        for folder in &declared.stands {
            if path.starts_with(&format!("{folder}/")) {
                std::fs::create_dir_all(scratch.path().join(folder)).unwrap();
            }
        }
    }
    let before = listed(scratch.path());
    let command: Vec<String> = declared.command.iter().map(named).collect();
    assert_eq!(command[0], "read-change");
    let output = Command::new(env!("CARGO_BIN_EXE_read-change"))
        .args(&command[1..])
        .current_dir(scratch.path())
        .env("HOME", home.path())
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .output()
        .unwrap();
    assert_eq!(listed(scratch.path()), before);
    output
}

/// Each path under `folder` with the bytes of each file.
fn listed(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut held = vec![];
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            held.extend(listed(&path));
            held.push((path, vec![]));
        } else {
            let bytes = std::fs::read(&path).unwrap();
            held.push((path, bytes));
        }
    }
    held.sort();
    held
}

fn facts(files: Files) -> Value {
    let output = run(files);
    let words = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{words}");
    serde_json::from_slice(&output.stdout).unwrap()
}

/// A change gives the same tasks and groups standing, by OpenSpec's
/// reading, as archived, by read-change's own.
#[test]
fn a_change_reads_the_same_standing_and_archived() {
    let mut expected = json!({
        "exists": true,
        "planned": true,
        "archived": false,
        "groups": [
            {},
            {"number": "1", "title": "Parser"},
            {"number": "2", "title": "Printer"},
        ],
        "tasks": [
            {"text": "0.1 before any group", "complete": false, "group": 0},
            {"text": "1.1 the grammar", "complete": true, "group": 1},
            {"text": "1.1.1 a task under a task", "complete": true, "group": 1},
            {"text": "1.2 half done", "complete": false, "group": 1},
            {"text": "1.3 numbered", "complete": false, "group": 1},
            {"text": "1.4 under a heading with no number", "complete": false, "group": 1},
        ],
    });
    let standing = documents("openspec/changes/parser");
    assert_eq!(facts(&planned(&standing)), expected);

    expected["exists"] = json!(false);
    expected["archived"] = json!(true);
    let archived = documents("openspec/changes/archive/2026-01-02-parser");
    assert_eq!(facts(&planned(&archived)), expected);
}

/// The repository's own schema says which documents make the plan and
/// which file tracks the tasks.
#[test]
fn a_change_is_read_under_its_repositorys_schema() {
    const SCHEMA: &str = "\
name: brief
version: 1
artifacts:
  - id: brief
    generates: brief.md
    description: The brief
    template: brief.md
    requires: []
  - id: plan
    generates: plan.md
    description: The plan
    template: plan.md
    requires: [brief]
apply:
  requires: [plan]
  tracks: plan.md
";
    let mut files = vec![
        ("openspec/config.yaml", "schema: brief\n"),
        ("openspec/schemas/brief/schema.yaml", SCHEMA),
        ("openspec/schemas/brief/templates/brief.md", "# Brief\n"),
        ("openspec/schemas/brief/templates/plan.md", "# Plan\n"),
        (
            "openspec/changes/parser/plan.md",
            "## 1. Parser\n- [x] 1.1 a\n",
        ),
    ];
    let mut expected = json!({
        "exists": true,
        "planned": false,
        "archived": false,
        "groups": [{"number": "1", "title": "Parser"}],
        "tasks": [{"text": "1.1 a", "complete": true, "group": 0}],
    });
    assert_eq!(facts(&files), expected);

    files.push(("openspec/changes/parser/brief.md", "# Brief\n"));
    expected["planned"] = json!(true);
    assert_eq!(facts(&files), expected);
}

/// What OpenSpec refuses gives no answer, and OpenSpec's own reason.
#[test]
fn a_change_that_openspec_refuses_gives_no_answer() {
    let output = run(&[
        (
            "openspec/changes/parser/.openspec.yaml",
            "schema: missing\n",
        ),
        ("openspec/changes/parser/proposal.md", "## Why\n"),
    ]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let words = String::from_utf8_lossy(&output.stderr);
    assert!(words.contains("Unknown schema 'missing'"), "{words}");
}
