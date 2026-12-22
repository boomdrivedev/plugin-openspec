# plugin-openspec's own flake: check-openspec for each system of the
# family, which a project pins with its other tools and runs from a task of
# its own, or from its `nix flake check`, beside the openspec it pins
# (a-plugins-check-is-a-program-that-its-project-pins-and-runs). The
# package names no version: the project pins a tag. The development shell is
# devenv's (devenv.nix), and flake.lock's nixpkgs is the one that
# devenv.lock's is made from, which nix:typecheck holds. The rest of the
# flake is under nix/, the moon project `nix`.
{
  description = "plugin-openspec: OpenSpec's parts for the Boomdrive family, check-openspec among them";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs =
    { self, nixpkgs }:
    let
      forAll =
        f:
        nixpkgs.lib.genAttrs [
          "aarch64-darwin"
          "aarch64-linux"
          "x86_64-linux"
        ] (system: f system nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAll (
        _: pkgs: rec {
          check-openspec = pkgs.callPackage ./nix/check-openspec.nix { };
          default = check-openspec;
        }
      );

      checks = forAll (
        system: pkgs: {
          check-openspec = pkgs.callPackage ./nix/in-a-build.nix {
            inherit (self.packages.${system}) check-openspec;
            openspec = import ./nix/openspec.nix { inherit pkgs; };
          };
        }
      );
    };
}
