#!/bin/sh
# root:licenses: the license of each dependency that the tree's build
# resolves, for every ecosystem and platform of what it ships
# (a-tools-dependencies-leave-its-license-free). The tree holds no
# program yet, so it resolves no dependency, and this check reads no
# package manager's licenses. A check that a gate requires fails what it
# cannot read (a-gate-check-fails-what-it-cannot-read): so each manifest
# or lockfile of a package manager in the tree, tracked or not yet added,
# fails it, named, until the change that brings it teaches this check to
# read the licenses it resolves. devenv.lock pins the shell's tools, which
# the plugin does not ship, and is no dependency.
set -eu

found=$(git ls-files --cached --others --exclude-standard -- \
  ':(glob)**/Cargo.toml' ':(glob)**/Cargo.lock' \
  ':(glob)**/package.json' ':(glob)**/package-lock.json' \
  ':(glob)**/npm-shrinkwrap.json' ':(glob)**/pnpm-lock.yaml' \
  ':(glob)**/yarn.lock' ':(glob)**/bun.lock' ':(glob)**/bun.lockb' \
  ':(glob)**/deno.json' ':(glob)**/deno.jsonc' ':(glob)**/deno.lock' \
  ':(glob)**/go.mod' ':(glob)**/go.sum' \
  ':(glob)**/pyproject.toml' ':(glob)**/requirements*.txt' \
  ':(glob)**/setup.py' ':(glob)**/setup.cfg' ':(glob)**/uv.lock' \
  ':(glob)**/poetry.lock' ':(glob)**/Pipfile' ':(glob)**/Pipfile.lock' \
  ':(glob)**/Gemfile' ':(glob)**/Gemfile.lock' ':(glob)**/*.gemspec' \
  ':(glob)**/composer.json' ':(glob)**/composer.lock' \
  ':(glob)**/pom.xml' ':(glob)**/build.gradle' ':(glob)**/build.gradle.kts' \
  ':(glob)**/Package.swift' ':(glob)**/Package.resolved' \
  ':(glob)**/mix.exs' ':(glob)**/mix.lock' \
  ':(glob)**/*.csproj' ':(glob)**/packages.lock.json' \
  ':(glob)**/pubspec.yaml' ':(glob)**/pubspec.lock')

if [ -n "$found" ]; then
  printf '%s\n' "$found" |
    sed 's/^/check-licenses: /; s/$/: a package manager'"'"'s file whose licenses this check does not read/' >&2
  exit 1
fi
echo "check-licenses: the tree holds no package manager's manifest or lockfile, so it resolves no dependency"
