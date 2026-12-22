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

**Status:** the skills are built. flume's part and sluice's part are
designed, not built: `flume/` and `sluice/` are empty, and their code
follows the plugin's claims in Boom.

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
```
