---
name: change-or-fix
description: Decide whether work is an OpenSpec change, a fix or a chore, in a repository whose specs are OpenSpec's, and what each one does to the specs. Use before you start work that no one has named as one of the three, before you create an OpenSpec change, and when a fix, a version bump, a rename or other small work makes the words of a spec under openspec/specs/ false.
---

# A change, a fix or a chore

This skill holds in a repository whose specs are OpenSpec's, under `openspec/specs/`. A repository on another task system keeps that system's own rule.

## Which one it is

Where your brief already names the work as a change, a fix or a chore, it is that. Otherwise ask in this order, and stop at the first yes:

1. **Does it design behavior, new or meant to differ from what stands, or need a decision that no design has made?** It is an **OpenSpec change**.
2. **Is something broken: a red check, or a defect in behavior that was already meant?** It is a **fix**.
3. **Anything else** is a **chore**: a tool or dependency bump, a pin or a setting aligned, a rename, a stale instruction or citation, tests moved.

The size of the work does not decide it, and neither does a spec that states the old words. A version number written in a spec does not turn its bump into a change.

If a fix or a chore turns out to need new behavior or a decision, stop and say so. Do not design it inside the fix, and do not start an OpenSpec change on your own: a change comes from a plan that a person approved (`every-change-comes-from-an-approved-plan`).

## What each one does to the specs

| Work | OpenSpec change | The specs |
|---|---|---|
| Change | yes: a proposal, a delta spec and tasks, with a design where one is needed | the delta alters them when the change is archived |
| Fix or chore that makes a spec's words false | none | edit those words in `openspec/specs/`, in the same commit as the work |
| Fix or chore that leaves every spec true | none | leave them |

A fix or a chore writes no `proposal.md`, no `design.md`, no `tasks.md`, no delta spec and no archive (`a-fix-or-a-chore-edits-a-specs-text-and-writes-no-openspec-change`).

## A fix or a chore, step by step

1. Do the work.
2. Search `openspec/specs/` for what the work made false: the old value, name, path or behavior.
3. Edit only those words, so that the spec states what is now true. Keep each requirement's heading and its scenarios' form.
4. If you edited a spec, validate the specs with the repository's own check of them, or with `openspec validate --specs --strict`, run the way the repository runs its checks.
5. Commit the work and the spec's words together.

A fix has one regression test that fails without it, at the lowest layer that shows the bug. Where a test was wrong, correct that test and say why in the commit. A chore adds no test (`the-tests-a-change-needs-come-from-its-tier-and-its-kind`).

## An OpenSpec change

Use OpenSpec's skills: `openspec-propose` writes the whole change, `openspec-apply-change` builds it, `openspec-verify-change` checks it, and `openspec-archive-change` archives it into the specs. Each one that writes or applies a change says how its tests are chosen.

## Examples

- A pinned version moves from 1.4 to 1.5, and a spec names 1.4: a chore. Its commit edits the version in the spec.
- A command exits 0 where its spec says 1: a fix. The spec is already true, so no spec is edited.
- A setting held a wrong value from the start, and a spec repeats it: a fix. Its commit corrects the setting and the spec's words.
- Tests move to another folder, and no spec names them: a chore that edits no spec.
- A command gains a flag that users will rely on: an OpenSpec change.
