#!/bin/sh
# The cases of check-openspec, which check-openspec:test runs: each runs
# check-openspec.sh, with the openspec on PATH, over a scratch tree of its
# own, holding OpenSpec's configuration, a spec alpha and what the case
# adds, written here as data, and reads its exit and its words. It prints
# each failure as one line, check-openspec: <case>: <what>, and exits
# non-zero where any case fails.
set -eu

program=$(cd "$(dirname "$0")/.." && pwd)/check-openspec.sh
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cases=0
failed=0

# A case's tree: OpenSpec's configuration and the spec alpha, a Purpose
# and one requirement, One, with a scenario.
fresh() {
  cases=$((cases + 1))
  tree=$scratch/$cases
  mkdir -p "$tree/openspec/specs/alpha" "$tree/openspec/changes"
  echo 'schema: spec-driven' >"$tree/openspec/config.yaml"
  cat >"$tree/openspec/specs/alpha/spec.md" <<'EOF'
# alpha Specification

## Purpose

The spec alpha, which each case's changes are applied to, holding one requirement.

## Requirements

### Requirement: One

The system SHALL do one thing.

#### Scenario: One is done

- **WHEN** one thing is asked
- **THEN** the system does it
EOF
}

# An open change `$1` in the case's tree: its proposal and its tasks, one
# task unchecked. Its delta of the spec `$2` is read from the input.
change() {
  dir=$tree/openspec/changes/$1
  mkdir -p "$dir/specs/$2"
  cat >"$dir/proposal.md" <<EOF
# $1

## Why

The case's change $1, which check-openspec is run over to see what it says.

## What Changes

- The spec $2 changes as the case's delta says.
EOF
  cat >"$dir/tasks.md" <<'EOF'
## 1. The work

- [ ] 1.1 Do the work.
EOF
  cat >"$dir/specs/$2/spec.md"
}

# check-openspec run over the case's tree: its exit and its words.
check() {
  status=0
  sh "$program" "$tree" >"$tree.out" 2>&1 </dev/null || status=$?
  out=$(cat "$tree.out")
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "check-openspec: $named: $what"
    failed=1
  fi
}

# `$1` holds `$2`.
says() {
  case $1 in *"$2"*) ;; *) return 1 ;; esac
}

# Each file under the case's openspec/ with its checksum, in order.
sums() {
  (cd "$tree" && find openspec -type f | sort | while read -r file; do
    printf '%s %s\n' "$file" "$(cksum <"$file")"
  done)
}

# A requirement's text past OpenSpec's 500 characters, starting `$1`.
long() {
  text=$1
  while [ ${#text} -le 500 ]; do
    text="$text, and then one thing more"
  done
  printf '%s.\n' "$text"
}

named="An open change that does not validate"
fresh
change adds-two-with-no-scenario alpha <<'EOF'
## ADDED Requirements

### Requirement: Two

The system SHALL do a second thing.
EOF
check
expect "$named" "it exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the change: $out" says "$out" "adds-two-with-no-scenario"
expect "$named" "it names not Two: $out" says "$out" "Two"

named="An added requirement past OpenSpec's length"
fresh
change adds-two-long alpha <<EOF
## ADDED Requirements

### Requirement: Two

$(long "The system SHALL do a second thing")

#### Scenario: Two is done

- **WHEN** a second thing is asked
- **THEN** the system does it
EOF
check
expect "$named" "it exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the change: $out" says "$out" "adds-two-long"
expect "$named" "it gives not OpenSpec's words that the requirement is very long: $out" \
  says "$out" "very long"

named="A change archive refuses"
fresh
change adds-one-again alpha <<'EOF'
## ADDED Requirements

### Requirement: One

The system SHALL do one thing again.

#### Scenario: One is done again

- **WHEN** one thing is asked again
- **THEN** the system does it again
EOF
check
expect "$named" "it exits $status" [ "$status" -ne 0 ]
expect "$named" "it says not that the change would not archive: $out" \
  says "$out" "adds-one-again would not archive"
expect "$named" "it gives not OpenSpec's words that One already exists: $out" \
  says "$out" "already exists"

named="A new capability with no Purpose"
fresh
change adds-beta beta <<'EOF'
## ADDED Requirements

### Requirement: Beta

The system SHALL do what beta does.

#### Scenario: Beta is done

- **WHEN** beta is asked
- **THEN** the system does it
EOF
check
expect "$named" "it exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the change and beta: $out" \
  says "$out" "adds-beta would not archive cleanly: the spec beta"
expect "$named" "it gives not OpenSpec's words that the Purpose is a placeholder: $out" \
  says "$out" "placeholder"

named="A modified requirement past OpenSpec's length"
fresh
change makes-one-long alpha <<EOF
## MODIFIED Requirements

### Requirement: One

$(long "The system SHALL do one thing")

#### Scenario: One is done

- **WHEN** one thing is asked
- **THEN** the system does it
EOF
check
expect "$named" "it exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the change and alpha: $out" \
  says "$out" "makes-one-long would not archive cleanly: the spec alpha"
expect "$named" "it gives not OpenSpec's words that the requirement is very long: $out" \
  says "$out" "very long"

named="Each change alone, its tasks open"
fresh
for name in adds-two adds-two-too; do
  change "$name" alpha <<'EOF'
## ADDED Requirements

### Requirement: Two

The system SHALL do a second thing.

#### Scenario: Two is done

- **WHEN** a second thing is asked
- **THEN** the system does it
EOF
done
before=$(sums)
check
after=$(sums)
expect "$named" "it exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it says not that two changes are open and valid: $out" \
  says "$out" "changes: 2 open, each valid"
expect "$named" "it says not that the one spec is valid: $out" \
  says "$out" "specs: 1, each valid"
expect "$named" "a file under openspec/ changed: before $before; after $after" \
  [ "$before" = "$after" ]
expect "$named" "it made $tree/openspec/changes/archive" \
  [ ! -e "$tree/openspec/changes/archive" ]

named="A spec that does not validate"
fresh
mkdir "$tree/openspec/specs/gamma"
cat >"$tree/openspec/specs/gamma/spec.md" <<'EOF'
# gamma Specification

## Purpose

The spec gamma, whose one requirement no scenario shows, which OpenSpec refuses.

## Requirements

### Requirement: Three

The system SHALL do a third thing.
EOF
check
expect "$named" "it exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the specs: $out" says "$out" "specs: the specs fail"
expect "$named" "it names not gamma: $out" says "$out" "spec/gamma"
expect "$named" "it says not that the changes pass: $out" says "$out" "changes: 0 open"

named="A tree with no openspec folder, under one that has it"
fresh
tree=$tree/openspec
check
expect "$named" "it exits $status" [ "$status" -ne 0 ]
expect "$named" "it says not what is missing: $out" says "$out" "holds no openspec/ folder"

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "check-openspec: every case holds, $cases of them"
