{
  lib,
  rustPlatform,
  makeWrapper,
  github-linguist,
}:

let
  manifest = (lib.importTOML ./Cargo.toml).package;
in
rustPlatform.buildRustPackage {
  pname = "analyzer";
  inherit (manifest) version;

  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
    ];
  };

  cargoLock.lockFile = ./Cargo.lock;

  nativeBuildInputs = [ makeWrapper ];

  postInstall = ''
    wrapProgram $out/bin/analyzer \
      --set-default ANALYZER_LINGUIST ${lib.getExe' github-linguist "github-linguist"}
  '';

  meta = {
    description = "Show language percentages and lines of code for a project";
    homepage = "https://github.com/ducky789/analyzer";
    mainProgram = "analyzer";
    platforms = lib.platforms.all;
  };
}
