let
  sources = import ./npins;
  pkgs = import sources.nixpkgs {};
in pkgs.mkShell {
    buildInputs = [ pkgs.cargo pkgs.rustc ];
  }
