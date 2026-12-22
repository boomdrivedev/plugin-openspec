//! The changes that need no `openspec`: one that stands nowhere, one that
//! is archived, and what cannot be read.

use super::*;
use tempfile::TempDir;

/// The files of a tree, each a path and its text. A path that ends in `/`
/// is a folder.
type Files<'a> = &'a [(&'a str, &'a str)];

/// A tree that holds `files`.
fn tree(files: Files) -> TempDir {
    let tree = TempDir::new().unwrap();
    for (path, text) in files {
        let path = tree.path().join(path);
        if path.to_string_lossy().ends_with('/') {
            std::fs::create_dir_all(path).unwrap();
        } else {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }
    tree
}

/// The answer for `name` in the tree of `files`, asking no `openspec`.
fn answer(files: Files, name: &str) -> String {
    let tree = tree(files);
    match read(tree.path(), name, &|_| panic!("openspec was asked")) {
        Ok(facts) => serde_json::to_string_pretty(&facts).unwrap(),
        Err(reason) => {
            format!("could not read: {reason}").replace(tree.path().to_str().unwrap(), "<tree>")
        }
    }
}

/// Each case's answer, under the case's name. A case is its name, the
/// change's and the tree's files.
fn table(cases: &[(&str, &str, Files)]) -> String {
    cases
        .iter()
        .map(|(case, name, files)| format!("# {case}\n{}\n", answer(files, name)))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_change_that_does_not_stand_is_read_from_the_archive_alone() {
    const PLAN: &str = "schema:\n  name: planned\napply:\n  tracks: plans/*.md\n";
    let answers = table(&[
        (
            "in no folder",
            "parser",
            &[
                ("openspec/specs/", ""),
                (
                    "openspec/changes/archive/2026-01-02-other-parser/tasks.md",
                    "- [x] a\n",
                ),
            ],
        ),
        (
            "archived twice, the newest read",
            "parser",
            &[
                (
                    "openspec/changes/archive/2026-01-02-parser/tasks.md",
                    "- [ ] old\n",
                ),
                (
                    "openspec/changes/archive/2026-02-01-parser/tasks.md",
                    "## 1. New\n- [x] new\n",
                ),
            ],
        ),
        (
            "archived under its own date",
            "2026-01-02-parser",
            &[(
                "openspec/changes/archive/2026-01-02-parser/tasks.md",
                "- [x] a\n",
            )],
        ),
        (
            "archived under a schema that tracks other files",
            "parser",
            &[
                ("openspec/schemas/planned/schema.yaml", PLAN),
                (
                    "openspec/changes/archive/2026-01-02-parser/.openspec.yaml",
                    "schema: planned\n",
                ),
                (
                    "openspec/changes/archive/2026-01-02-parser/tasks.md",
                    "- [ ] not tracked\n",
                ),
                (
                    "openspec/changes/archive/2026-01-02-parser/plans/a.md",
                    "## 1. A\n- [x] a\n",
                ),
                (
                    "openspec/changes/archive/2026-01-02-parser/plans/b.md",
                    "- [ ] loose\n## 1. B\n- [x] b\n",
                ),
            ],
        ),
        (
            "a store named by a tree that plans for itself",
            "parser",
            &[
                ("openspec/config.yaml", "store: team-plans\n"),
                ("openspec/changes/", ""),
            ],
        ),
    ]);
    insta::assert_snapshot!(answers);
}

#[test]
fn what_cannot_be_read_is_refused_with_its_reason() {
    let answers = table(&[
        ("a name that leaves the folder", "../parser", &[]),
        ("the archive's own name", "archive", &[]),
        (
            "a store that the configuration names",
            "parser",
            &[("openspec/config.yml", "store: team-plans\n")],
        ),
        (
            "a store at the changes' folder",
            "parser",
            &[
                ("openspec/specs/", ""),
                (
                    "openspec/changes/.openspec-store/store.yaml",
                    "version: 1\nid: changes\n",
                ),
            ],
        ),
        (
            "a store at the specs' folder",
            "parser",
            &[(
                "openspec/specs/.openspec-store/store.yaml",
                "version: 1\nid: specs\n",
            )],
        ),
        (
            "a store's mark that names none",
            "parser",
            &[(
                "openspec/changes/.openspec-store/store.yaml",
                "version: 1\n",
            )],
        ),
        (
            "a store that is no id",
            "parser",
            &[("openspec/config.yaml", "store: [team-plans]\n")],
        ),
        (
            "a configuration that is not YAML",
            "parser",
            &[("openspec/config.yaml", "store: 'team\n")],
        ),
    ]);
    insta::assert_snapshot!(answers);
}
