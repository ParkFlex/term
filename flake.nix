{
  description = "parkflex-term";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { nixpkgs, rust-overlay, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };
        dlopenLibraries = with pkgs; [
          libxkbcommon
          vulkan-loader
          wayland
          openssl
        ];
        nativeInputs = with pkgs; [
          cargo
          pkg-config
          rust-bin.stable.latest.default
          openssl
        ];
      in
        {
          packages.default = pkgs.rustPlatform.buildRustPackage rec {
            pname = "term";
            version = "unstable";
            src = ./.;

            cargoLock = {
              lockFile = ./Cargo.lock;
            };

            nativeBuildInputs = nativeInputs;

            buildInputs = dlopenLibraries;
          };
          devShells.default = pkgs.mkShell rec {
              nativeBuildInputs = nativeInputs;

              env.RUSTFLAGS = "-C link-arg=-Wl,-rpath,${nixpkgs.lib.makeLibraryPath dlopenLibraries}";
            };
        }
    );
  }
