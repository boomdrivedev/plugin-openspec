# plugin-template
Template for a Boomdrive plugin repository

## plugin-openspec

plugin-openspec is the Boomdrive plugin of OpenSpec, the task system.
Of the family's tools, only it holds code that reads OpenSpec's files or
runs OpenSpec's commands, and it gives each tool its part in a folder
named for that tool: flume its change reader and OpenSpec's flows as
kinds of its own (`flume/`), sluice OpenSpec's two checks of the gate
(`sluice/`), and the agents OpenSpec's workflow skills and the family
skill `change-or-fix` (`skills/`). Boom's narrative
`how-a-task-systems-plugin-fills-flumes-change-seam` explains the
design, with the claims that it includes.

**Status:** flume's change reader and the skills are built. OpenSpec's
flows as flume's kinds and sluice's part are designed, not built, and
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

## The skills

Each folder of `skills/` is one skill in the open Agent Skills format,
for any agent.

- `skills/openspec-*/` holds OpenSpec's ten workflow skills, as the
  OpenSpec that `devenv.nix` pins writes them, with the family's words on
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
sluice exec main                            # the gate's checks, check-static
sluice exec main -- moon run root:format    # one task
sluice exec main -- moon run read-change:end-to-end  # the program, with openspec
```
