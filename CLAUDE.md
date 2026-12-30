# plugin-openspec

plugin-openspec is the Boomdrive plugin of OpenSpec, the task system.
Of the family's tools, only it holds code that parses or interprets
OpenSpec's files or runs OpenSpec's commands, and each other tool takes
a change's facts from flume
(`only-a-task-systems-plugin-interprets-its-files-or-runs-its-commands`).
It gives each part in a folder named for the tool that reads it, and
holds no manifest (`a-plugin-gives-each-part-under-a-name-one-tool-owns`):
`flume/` for flume's change reader and OpenSpec's flows as kinds of its
own, and `skills/` for OpenSpec's workflow skills and the family skill
`change-or-fix`. A program that a part runs is a crate at the root, named
for its command. The plugin's check is a program too, `check-openspec/`, a
shell script that each repository pins as an output of the flake and runs
from a task of its own, so the plugin holds no file for sluice
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs`).
Two parts and the check are built. flume's change reader is
`flume/change-reader.toml`, which declares it, and `read-change/`, its
program. The skills are `skills/`: the README's *The skills* says which of
their words are OpenSpec's, which are the family's, and how the skills
follow the pin of `openspec`. The README's *The check* says what
`check-openspec` holds a repository to. OpenSpec's flows are designed, not
built.

## The design

plugin-openspec's design is in Boom. Its narrative is
`how-a-task-systems-plugin-fills-flumes-change-seam`: `boom show
how-a-task-systems-plugin-fills-flumes-change-seam` gives it with each
claim that it includes, and `boom page
how-a-task-systems-plugin-fills-flumes-change-seam` serves it for a
person to read. Start from
`a-change-reader-is-a-command-its-plugin-gives`,
`the-change-seam-reads-a-change-at-a-revision-and-writes-nothing`,
`each-openspec-flow-is-a-kind-of-plugin-openspecs-own`,
`the-open-changes-check-is-one-plugins-check-that-sluice-runs`,
`the-specs-check-is-one-plugins-check-that-sluice-runs` and
`plugin-openspec-gives-openspecs-skills-and-the-change-or-fix-skill`.

The plugin runs no program of a family tool's own, so it is a
repository of its own, made from the plugin template
(`a-plugin-that-runs-its-tools-program-lives-in-the-tools-repository`).
It ships only its own program, and each repository that takes it pins
`openspec`, the program its parts run
(`a-plugin-ships-only-its-own-program-and-a-repository-pins-each-other-tool`).
This repository pins `openspec` for its own checks in the same way.
Where this repository and Boom disagree, Boom wins. plugin-openspec's
own work comes through Flume.

## Structure

The drawing of the structure, in C4, is `structure/`: this repository's part is `structure/plugin-openspec.c4`.
A box or an arrow changes in the commit that changes its code, and `root:lint-structure` checks the drawing.

## The family

**The family.** This plugin works with the tools of the Boomdrive
family: sluice (the merge queue), flume (places and their agents),
Boomdrive (the runner), timber, weir and boom. Each tool's claims are
in Boom, `boom query --repository <tool>`. Before designing or fixing a
behavior here, look at how the related tools do the same thing, in
their code and their claims: readiness, configuration, credentials,
retries, what a place is. Where two tools do one thing, reconcile them
into one design with one owner the others call or cite, and say so in
the design. Never fix one tool alone when the cause is that the tools
differ.

## Rules and decisions

plugin-openspec's rules and decisions are claims in Boom, and nowhere
else. This repository keeps no decision records and no rule pages.
Before you change a file, read the claims that bind it:
`boom query --path plugin-openspec:<file>`. `boom query --repository
plugin-openspec` gives every claim that stands for plugin-openspec, and
`boom search <words>` finds a claim by its words. Only an accepted
version binds work.

A design or a commit that relies on a claim names it. One that departs
from a claim names it and says why. A new rule or decision that guides
other work in its scope (the whole system, a context or this
repository) is proposed to Boom as a claim, with `boom propose`, naming
its provenance
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
A change to a rule or a decision is a new version of the claim that
covers it, which amends the version that it replaces. The claim stays
proposed until a person accepts it in Boom.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`, and every build, check and test through
sluice, `sluice exec main -- <command>`, which runs it in devenv's
environment
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). moon
runs the checks, tagged by layer (`.moon/workspace.yml`).
`.config/sluice.toml` requires `#check-static`, `check-openspec:test` and
`nix:build` of main and of each bolt, for the projects a candidate
affects.

| tag | what | who requires it |
|---|---|---|
| `check-static` | the root's format (treefmt, each formatter `treefmt.nix` configures, shellcheck among them), lint (statix over the tree's Nix), commits (each commit since the newest version tag is a Conventional Commit, by git-cliff under `cliff.toml`), licenses (the license of each dependency the tree resolves, each crate's by cargo-deny under `deny.toml`) and drawing (LikeC4, `root:lint-structure`), and each program's format, lint and typecheck | main and `bolt/*` |
| `check-fast` | the same tasks but the drawing's, and each program's tests that start no process | no gate |
| `check-e2e` | each program run as its part declares it, with the pinned `openspec`: `check-openspec:test` holds `check-openspec`'s cases | main and `bolt/*`, `check-openspec:test` alone |
| none | `nix:build`: the flake's package, run once inside a Nix build | main and `bolt/*` |

Run the gate's checks through sluice, so the agents on this host take
turns under its bound: once your work is committed, `sluice exec main`
for the gate's checks, and `sluice exec main -- moon run <project>:<task>`
for one task. Then submit. The projects are `root`, `nix`, the flake, and
one for each program, `read-change` and `check-openspec`: a new program is
listed in `.moon/workspace.yml` with its own checks, in the change that
gives it.
A change to `read-change` or to `flume/change-reader.toml` also runs
`read-change:end-to-end`, which no gate runs.

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched:
`root:commits` refuses any other in the gate.

## Versions

timber publishes each landing on main that changes a path of
`.config/timber.toml` as a version, and tags it
(`.github/workflows/timber.yml`, `cliff.toml`). A new program, or a new
file that the flake, a program, the skills or flume's part is built from,
is added to those paths in the change that gives it
(`a-components-paths-hold-every-file-its-release-is-built-from`).
