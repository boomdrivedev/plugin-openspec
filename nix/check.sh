#!/bin/sh
# nix:typecheck: flake.lock's nixpkgs is the one devenv.lock's is made
# from, so the flake's check runs the openspec the shell runs and the gate,
# which reaches no network, finds it in the store, where entering the shell
# put it. Then every output of the flake evaluates, for each system, and
# nothing is built.
set -eu

# The revision that the lock file `$1` holds its input `$2` at.
revision() {
  nix-instantiate --eval --strict --raw --expr \
    "(builtins.fromJSON (builtins.readFile ./$1)).nodes.$2.locked.rev"
}

flake=$(revision flake.lock nixpkgs)
devenv=$(revision devenv.lock nixpkgs-src)
if [ "$flake" != "$devenv" ]; then
  echo "nix: flake.lock holds nixpkgs at $flake, and devenv.lock's is made from $devenv: nix flake update --override-input nixpkgs github:NixOS/nixpkgs/$devenv" >&2
  exit 1
fi

nix --extra-experimental-features 'nix-command flakes' \
  flake check --all-systems --no-build --no-write-lock-file
