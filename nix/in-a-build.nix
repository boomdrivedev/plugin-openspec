# check-openspec run inside a Nix build, as a project whose gate is `nix
# flake check` runs it: over a tree in the store, which no one can write,
# with no git history and no writable home, and in Nix's sandbox with no
# network. The tree holds one spec and one open change that adds to it.
{
  runCommand,
  check-openspec,
  openspec,
}:
let
  tree = runCommand "specs" { } ''
    change=$out/openspec/changes/adds-two
    mkdir -p "$out/openspec/specs/alpha" "$change/specs/alpha"
    echo 'schema: spec-driven' >"$out/openspec/config.yaml"
    cat >"$out/openspec/specs/alpha/spec.md" <<'END'
    # alpha Specification

    ## Purpose

    The spec alpha, which the open change adds to, holding one requirement.

    ## Requirements

    ### Requirement: One

    The system SHALL do one thing.

    #### Scenario: One is done

    - **WHEN** one thing is asked
    - **THEN** the system does it
    END
    cat >"$change/proposal.md" <<'END'
    # adds-two

    ## Why

    The system does one thing, and is asked for a second one.

    ## What Changes

    - The spec alpha gains the requirement Two.
    END
    printf '## 1. The work\n\n- [ ] 1.1 Do the work.\n' >"$change/tasks.md"
    cat >"$change/specs/alpha/spec.md" <<'END'
    ## ADDED Requirements

    ### Requirement: Two

    The system SHALL do a second thing.

    #### Scenario: Two is done

    - **WHEN** a second thing is asked
    - **THEN** the system does it
    END
  '';
in
runCommand "check-openspec-in-a-build"
  {
    nativeBuildInputs = [
      check-openspec
      openspec
    ];
  }
  ''
    check-openspec ${tree} | tee "$out"
    grep -q '^specs: 1, ' "$out"
    grep -q '^changes: 1 open, ' "$out"
  ''
