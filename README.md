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

**Status: designed, not built.** This repository holds the scaffold:
the plugin's three folders, each empty, and the checks of the tree. The
code follows the plugin's claims in Boom.

## Working here

```sh
sluice exec main                            # the gate's checks, check-static
sluice exec main -- moon run root:format    # one task
```
