# OpenSpec, the program the plugin's parts run, which this repository's
# own checks of them run, in the devenv shell and in the flake's check: the
# release rollway and the family's kits pin, built as nixpkgs builds its
# older one. The plugin ships no openspec; each repository that takes the
# plugin pins its own
# (a-plugin-ships-only-its-own-program-and-a-repository-pins-each-other-tool).
# Bump the version, then each hash from the mismatch the build reports,
# then write skills/openspec-*/ afresh, as the README's The skills says.
{ pkgs }:
pkgs.openspec.overrideAttrs (
  finalAttrs: _: {
    version = "1.14.3";
    src = pkgs.fetchFromGitHub {
      owner = "Fission-AI";
      repo = "OpenSpec";
      tag = "v${finalAttrs.version}";
      hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
    };
    pnpmDeps = pkgs.fetchPnpmDeps {
      inherit (finalAttrs) pname version src;
      pnpm = pkgs.pnpm_10;
      fetcherVersion = 3;
      hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
    };
  }
)
