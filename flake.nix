{
  description = "Linux and Windows x86_64 builds of Isles of the Caliph";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    # Keep the Linux download compatible with the glibc on Ubuntu 24.04.
    linux-baseline.url = "github:NixOS/nixpkgs/nixos-24.05";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs = { nixpkgs, linux-baseline, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; overlays = [ rust-overlay.overlays.default ]; };
      linux = import linux-baseline { inherit system; };
      win = pkgs.pkgsCross.mingw-msvcrt-x86_64;
      cc = win.stdenv.cc;
      prefix = cc.targetPrefix;
      staticThreads = pkg: pkg.overrideAttrs { dontDisableStatic = true; };
      pthreads = staticThreads win.windows.pthreads;
      mcfgthreads = staticThreads win.windows.mcfgthreads;
      winLinker = pkgs.writeShellScript "isles-mingw-link" ''
        unset NIX_CFLAGS_COMPILE NIX_LDFLAGS LIBRARY_PATH
        exec ${cc}/bin/${prefix}gcc -static -L${pthreads}/lib -L${mcfgthreads}/lib "$@"
      '';
      mkShell = linux.mkShell.override { stdenv = linux.overrideCC linux.stdenv linux.gcc_multi; };
    in {
      devShells.${system}.default = mkShell {
        packages = [
          (pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml)
          linux.python3 linux.patchelf linux.jq
        ];
        buildInputs = [ linux.alsa-lib ];
        hardeningDisable = [ "fortify" "pic" "pie" "stackprotector" ];
        ISLES_BUILD_SHELL = "1";
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = winLinker;
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-C dlltool=${cc.bintools}/bin/${prefix}dlltool";
        shellHook = ''
          export PATH="${linux.binutils-unwrapped}/bin:$PATH:${cc}/bin:${cc.bintools}/bin"
          # Cargo executes Linux GUI tests inside this shell.
          export LD_LIBRARY_PATH="${linux.lib.makeLibraryPath [ linux.alsa-lib ]}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
          unset CARGO_TARGET_DIR
        '';
      };
    };
}
