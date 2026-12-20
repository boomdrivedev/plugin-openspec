#!/bin/sh
# root:commits: each commit since the newest v* tag that HEAD reaches is
# a Conventional Commit, by the convco the commit-msg hook runs, devenv's,
# under .versionrc, as the hook reads it. A session can skip the hook, and
# timber's publish names each version from the messages
# (a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it).
# Merge commits are not checked, nor a commit `git revert` wrote, which
# git-cliff leaves out of a version's notes (--ignore-reverts). Where HEAD
# reaches no v* tag, it checks each commit after the root commit: the
# plugin template's, which GitHub wrote as "Initial commit" when it made
# the repository, before any hook or gate held a commit here. convco names
# each commit it refuses and exits non-zero.
set -eu

last=$(git describe --tags --abbrev=0 --match 'v[0-9]*' HEAD 2>/dev/null || true)
if [ -z "$last" ]; then
  last=$(git rev-list --max-parents=0 HEAD | tail -n 1)
fi
convco check --config .versionrc --ignore-reverts "$last..HEAD"
echo "commits: each commit since $last is conventional"
