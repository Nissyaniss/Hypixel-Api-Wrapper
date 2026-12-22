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
    cargo-llvm-cov
    llvmPackages_23.bintools-unwrapped
  ];

  LLVM_COV = "${pkgs.llvmPackages_23.bintools-unwrapped}/bin/llvm-cov";
  LLVM_PROFDATA = "${pkgs.llvmPackages_23.bintools-unwrapped}/bin/llvm-profdata";
}
