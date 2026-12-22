# plugin-template
Template for a Boomdrive plugin repository

## plugin-openspec

plugin-openspec is the Boomdrive plugin of OpenSpec, the task system.
Of the family's tools, only it holds code that reads OpenSpec's files or
runs OpenSpec's commands, and it gives each tool its part in a folder
named for that tool: flume its change reader and OpenSpec's flows as
kinds of its own (`flume/`), and the agents OpenSpec's workflow skills and
the family skill `change-or-fix` (`skills/`). It also gives
`check-openspec`, the program that a repository's own gate runs over its
specs and its open changes. Boom's narrative
`how-a-task-systems-plugin-fills-flumes-change-seam` explains the
design, with the claims that it includes.

**Status:** flume's change reader, `check-openspec` and the skills are
built. OpenSpec's flows as flume's kinds are designed, not built, and
their code follows the plugin's claims in Boom.

## The change reader

`flume/change-reader.toml` declares what flume's change reader reads of a
revision and the command flume runs there, the plugin's program
`read-change` (`read-change/`). It prints one change's facts as JSON,
and writes nothing:

```console
$ read-change parser
{"exists":true,"planned":true,"archived":false,"groups":[{"number":"1","title":"Parser"}],"tasks":[{"text":"1.1 the grammar","complete":true,"group":0}]}
```

A standing change's `planned` and tasks are the answers of the `openspec`
on `PATH`, the one the repository pins. An archived change's tasks come
from the file that a schema in `openspec/schemas/` tracks them in, else
from `tasks.md`. Where the change cannot be read, as when an OpenSpec
store keeps it outside the revision, `read-change` says why on standard
error and exits with a status other than 0.

## The check

`check-openspec` (`check-openspec/`) checks the specs and the open changes
of the repository it runs in, or of the folder it is given:

```console
$ check-openspec
specs: 41, each valid under openspec validate --strict
changes: 2 open, each valid under openspec validate --strict and archiving to specs that pass it
```

The specs pass `openspec validate --specs --strict`, and the open changes
`openspec validate --changes --strict`. Each open change is archived alone
into a scratch copy of the specs, and each spec that the archive writes
passes `openspec validate --strict`. A task left unchecked fails nothing.
What fails is named, the specs or a change, with OpenSpec's own words, and
the exit status is then not 0.

A repository pins the program and `openspec` with its other tools, and
runs the program from a task of its own. It is an output of this flake,
`packages.<system>.check-openspec`, and takes `openspec` from `PATH`:

```yaml
# moon.yml
tasks:
  openspec:
    command: 'check-openspec'
    inputs: ['openspec/**/*', 'devenv.nix', 'devenv.yaml', 'devenv.lock'] # the pins of both programs
    tags: ['check-openspec']
```

It needs no network, no git history and no writable home, so a project
whose gate is `nix flake check` runs it as a check of its own:

```nix
checks.${system}.openspec = pkgs.runCommand "openspec" {
  nativeBuildInputs = [
    plugin-openspec.packages.${system}.check-openspec
    openspec # the project's own pin
  ];
} "check-openspec ${./.} | tee $out";
```

## Versions

Each landing on main that changes the flake, a program, the skills or
flume's part is a version, which timber publishes with a tag, `v` and the
version's number. A landing with a feature, a fix or a breaking change is
tagged `v<major>.<minor>.<patch>`, and any other `v<major>.<minor>.<patch>-pre.<count>`.
A change to anything else, such as this README, makes no version. This
lists the tags:

```sh
git ls-remote --tags https://github.com/boomdrivedev/plugin-openspec
```

A repository names a version by its tag, in the input that it takes the
flake by. With devenv:

```yaml
# devenv.yaml
inputs:
  plugin-openspec:
    url: github:boomdrivedev/plugin-openspec/v<version>
```

```nix
# devenv.nix
{ inputs, pkgs, ... }:
{
  packages = [
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
  ];
}
```

With a flake of its own:

```nix
inputs.plugin-openspec.url = "github:boomdrivedev/plugin-openspec/v<version>";
```

The repository moves to another version by changing the tag and updating
its lock file. To build one version's program alone:

```sh
nix build github:boomdrivedev/plugin-openspec/v<version>#check-openspec
```

## The skills

Each folder of `skills/` is one skill in the open Agent Skills format,
for any agent.

- `skills/openspec-*/` holds OpenSpec's ten workflow skills, as the
  OpenSpec that `nix/openspec.nix` pins writes them, with the family's words on
  tests added. The skills that write or apply a change (`propose`,
  `explore`, `ff`, `continue` and `apply`) end in one same section, *How
  a change's tests are chosen*. `verify` has the check *Requirement
  Proof*, and its *Scenario Coverage* asks for no test of a scenario. The
  other four are OpenSpec's, unchanged.
- `skills/change-or-fix/` is the family's own: when work is an OpenSpec
  change, a fix or a chore, and what each does to the specs. It changes
  when the claim
  `a-fix-or-a-chore-edits-a-specs-text-and-writes-no-openspec-change`
  changes.

When the pin of `openspec` moves, write OpenSpec's ten afresh, in
`devenv shell`:

```sh
scratch=$(mktemp -d)
mkdir -p "$scratch/config/openspec" "$scratch/tree"
echo '{"profile": "custom", "delivery": "skills", "workflows": ["propose",
  "explore", "new", "continue", "apply", "ff", "sync", "archive",
  "bulk-archive", "verify"]}' >"$scratch/config/openspec/config.json"
XDG_CONFIG_HOME="$scratch/config" OPENSPEC_TELEMETRY=0 openspec init \
  --tools agents --profile custom --no-animation "$scratch/tree"
cp -R "$scratch/tree/.agents/skills/"openspec-* skills/
```

`git diff skills/` then shows the family's words as removed. Put them
back before you commit.

## Working here

```sh
sluice exec main                            # the gate's checks
sluice exec main -- moon run root:format    # one task
sluice exec main -- moon run read-change:end-to-end  # the program, with openspec
sluice exec main -- moon run check-openspec:test     # check-openspec's cases
sluice exec main -- moon run nix:build      # the flake's package, run in a Nix build
```
