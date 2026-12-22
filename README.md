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

**Status:** flume's change reader is built. Every other part is
designed, not built, and its code follows the plugin's claims in Boom.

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

## Working here

```sh
sluice exec main                            # the gate's checks, check-static
sluice exec main -- moon run root:format    # one task
sluice exec main -- moon run read-change:end-to-end  # the program, with openspec
```
