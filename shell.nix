let
  pkgs = import <nixpkgs> {
    config = {
      allowUnfree = true;
    };
    overlays = [ ];
  };
in


pkgs.mkShellNoCC {
  packages = with pkgs; [
    nixd
    cargo
    rust-analyzer
    rustfmt
    clippy
    rustc
    nodejs
  ];
}
