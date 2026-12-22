# check-openspec as a package: its script, with the tools it reads and
# compares files with. It holds no openspec, which it takes from the PATH
# of whoever runs it
# (a-plugin-ships-only-its-own-program-and-a-repository-pins-each-other-tool).
{
  lib,
  stdenvNoCC,
  makeWrapper,
  runtimeShellPackage,
  coreutils,
  diffutils,
  findutils,
  gnugrep,
  gnused,
}:
stdenvNoCC.mkDerivation {
  name = "check-openspec";
  src = ../check-openspec/check-openspec.sh;
  dontUnpack = true;
  strictDeps = true;
  nativeBuildInputs = [ makeWrapper ];
  buildInputs = [ runtimeShellPackage ];
  installPhase = ''
    runHook preInstall
    install -Dm755 "$src" "$out/bin/check-openspec"
    patchShebangs --host "$out/bin"
    wrapProgram "$out/bin/check-openspec" --prefix PATH : ${
      lib.makeBinPath [
        coreutils
        diffutils
        findutils
        gnugrep
        gnused
      ]
    }
    runHook postInstall
  '';
  meta = {
    description = "Whether a repository's OpenSpec specs and open changes are valid, and each change archives cleanly";
    homepage = "https://github.com/boomdrivedev/plugin-openspec";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
    mainProgram = "check-openspec";
  };
}
