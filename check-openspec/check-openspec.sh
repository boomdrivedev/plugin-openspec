#!/bin/sh
# check-openspec: whether a repository's specs and its open changes are
# valid as OpenSpec takes them
# (the-specs-check-is-one-plugins-check-that-sluice-runs,
# the-open-changes-check-is-one-plugins-check-that-sluice-runs).
#
#   check-openspec [<root>]
#
# <root> is the folder holding openspec/, the current folder where it is
# not given. It writes nothing there.
#
# The specs pass openspec validate --specs --strict. Each open change
# under openspec/changes passes openspec validate --strict, and would
# archive cleanly: openspec archive, in a scratch copy of openspec/ holding
# the tree's specs, its configuration and that change alone, applies the
# change's deltas, and every spec the archive writes passes openspec
# validate --strict. OpenSpec's archive checks the specs it rebuilds
# without --strict, so a warning it lets through, such as a new
# capability's placeholder Purpose, fails here, before it is archived. A
# task left unchecked fails nothing, since a change is open while its tasks
# are worked. What fails is named, the specs or a change, with OpenSpec's
# words.
#
# openspec is the one on PATH, which the repository pins. It asks nothing,
# sends no telemetry, looks for no update, and has a home of its own in the
# scratch folder: so the check needs no network, no git history and no
# writable home, and no setting of a person's own changes its answer.
set -u

[ $# -le 1 ] || {
  echo "usage: check-openspec [<root>]" >&2
  exit 2
}
root=${1:-.}
specs=$root/openspec/specs

# openspec looks for its folder in the parents too, and would check theirs.
[ -d "$root/openspec" ] || {
  echo "check-openspec: $root holds no openspec/ folder" >&2
  exit 1
}
command -v openspec >/dev/null || {
  echo "check-openspec: no openspec on PATH: the repository pins its own" >&2
  exit 1
}

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/home" || exit 1

HOME=$scratch/home
OPENSPEC_TELEMETRY=0
OPENSPEC_NO_UPDATE_CHECK=1
OPEN_SPEC_INTERACTIVE=0
NO_COLOR=1
export HOME OPENSPEC_TELEMETRY OPENSPEC_NO_UPDATE_CHECK \
  OPEN_SPEC_INTERACTIVE NO_COLOR
unset XDG_CONFIG_HOME XDG_DATA_HOME

status=0
fail() {
  echo "$*" >&2
  status=1
}
# OpenSpec's words in the file `$1`, indented under the line that names
# what failed.
words() {
  sed 's/^/  /' "$1" >&2
}
# The id of each spec in the folder `$1`, its own folder there. OpenSpec
# reads no folder whose name starts with a dot.
ids() {
  [ -d "$1" ] || return 0
  (cd "$1" && find . -name spec.md -type f) |
    sed -e 's|^\./||' -e 's|/spec\.md$||' | grep -v -e '^\.' -e '/\.' |
    sort
}

if (cd "$root" && openspec validate --specs --strict --no-interactive) \
  >"$scratch/validate" 2>&1 </dev/null; then
  echo "specs: $(($(ids "$specs" | wc -l))), each valid under openspec validate --strict"
else
  fail "specs: the specs fail openspec validate --specs --strict:"
  words "$scratch/validate"
fi

changes=0
if ! (cd "$root" && openspec validate --changes --strict --no-interactive) \
  >"$scratch/validate" 2>&1 </dev/null; then
  changes=1
  fail "changes: the open changes fail openspec validate --changes --strict:"
  words "$scratch/validate"
fi

count=0
for dir in "$root"/openspec/changes/*/; do
  [ -d "$dir" ] || continue
  name=${dir%/}
  name=${name##*/}
  [ "$name" != archive ] || continue
  count=$((count + 1))

  # The copy is made writable, since a tree in the Nix store is not.
  copy=$scratch/changes/$name
  if ! {
    mkdir -p "$copy/openspec/changes" &&
      { [ ! -e "$root/openspec/config.yaml" ] ||
        cp "$root/openspec/config.yaml" "$copy/openspec/"; } &&
      { [ ! -d "$specs" ] || cp -R "$specs" "$copy/openspec/specs"; } &&
      cp -R "${dir%/}" "$copy/openspec/changes/$name" &&
      chmod -R u+w "$copy"
  } >"$scratch/copy" 2>&1; then
    changes=1
    fail "changes: $name could not be copied to be archived:"
    words "$scratch/copy"
    continue
  fi

  if ! (cd "$copy" && openspec archive "$name" --yes) \
    >"$scratch/archive" 2>&1 </dev/null; then
    changes=1
    fail "changes: $name would not archive: openspec archive refuses it:"
    words "$scratch/archive"
    continue
  fi

  # Each spec the archive wrote: the tree's specs hold no such file, or
  # another one.
  ids "$copy/openspec/specs" >"$scratch/ids"
  while read -r id; do
    if cmp -s "$copy/openspec/specs/$id/spec.md" "$specs/$id/spec.md"; then
      continue
    fi
    if ! (cd "$copy" && openspec validate "$id" --type spec --strict --no-interactive) \
      >"$scratch/spec" 2>&1 </dev/null; then
      changes=1
      fail "changes: $name would not archive cleanly: the spec $id it writes fails openspec validate --strict:"
      words "$scratch/spec"
    fi
  done <"$scratch/ids"
done

if [ "$changes" -eq 0 ]; then
  echo "changes: $count open, each valid under openspec validate --strict and archiving to specs that pass it"
fi
exit "$status"
