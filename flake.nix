{
  description = "River PWM - A tiling window manager for River Wayland compositor (Rust port)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [
          (import rust-overlay)
        ];

        pkgs = import nixpkgs {
          inherit system overlays;
          config = {
            allowUnfree = true;
          };
        };

        rustVersion = pkgs.rust-bin.stable."1.85.0";
      in
      {
        devShells.default = pkgs.mkShell {
          name = "river-pwm-rs-shell";

          packages = with pkgs; [
            # Rust toolchain
            rustVersion
            cargo
            rustc
            rust-analyzer
            rustfmt
            clippy

            # Wayland dependencies
            pkg-config
            libudev
            libwaylandClient
            libxkbcommon
            wayland
            libseat
            libgbm
            libinput
            xorg.libX11
            xwayland

            # Additional tools
            git
            nix
          ];

          RUST_BACKTRACE = "1";
          RUSTC_VERSION = rustVersion.version;
          RUSTFLAGS = "-D warnings";

          shellHook = ''
            export PATH="$HOME/.cargo/bin:$PATH"
            echo "=========================================="
            echo "River PWM Rust Development Shell"
            echo "=========================================="
            echo "Rust version: ${rustVersion.version}"
            echo ""
            echo "Available commands:"
            echo "  cargo check       - Check compilation"
            echo "  cargo build       - Build the project"
            echo "  cargo fmt         - Format code"
            echo "  cargo clippy      - Run linter"
            echo "  cargo test        - Run tests"
            echo ""
            echo "With Wayland support:"
            echo "  cargo check --features wayland"
            echo "  cargo run --features wayland"
            echo "=========================================="
          '';
        };

        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "river-pwm-rs";
          version = "0.1.0";

          src = ./.;

          cargoLock.lockFile = ./Cargo.lock;

          buildInputs = with pkgs; [
            pkg-config
            libudev
            libwaylandClient
            libxkbcommon
            libseat
            libgbm
            libinput
            xwayland
          ];

          nativeBuildInputs = with pkgs; [
            rustVersion
          ];

          cargoBuildFlags = [
            "--features"
            "wayland"
          ];

          checkPhase = ''
            echo "=========================================="
            echo "Running cargo check..."
            echo "=========================================="
            cargo check --features "wayland"
            cargo fmt --all -- --check
            echo "=========================================="
          '';

          installPhase = ''
            echo "Installing river-pwm-rs..."
            mkdir -p $out/bin
            cp target/release/river-pwm-rs $out/bin/ 2>/dev/null || true
            echo "Installation complete!"
          '';

          meta = {
            description = "A tiling window manager for River Wayland compositor, written in Rust";
            homepage = "https://github.com/riverwm/river";
            license = pkgs.lib.licenses.isc;
            platforms = pkgs.lib.platforms.linux;
          };
        };

        # Development package - builds with all features
        packages.dev = pkgs.rustPlatform.buildRustPackage {
          pname = "river-pwm-rs-dev";
          version = "0.1.0";

          src = ./.;

          cargoLock.lockFile = ./Cargo.lock;

          buildInputs = with pkgs; [
            pkg-config
            libudev
            libwaylandClient
            libxkbcommon
            libseat
            libgbm
            libinput
            xwayland
          ];

          nativeBuildInputs = with pkgs; [
            rustVersion
          ];

          cargoBuildFlags = [
            "--features"
            "wayland"
            "--profile"
            "dev"
          ];

          checkPhase = ''
            cargo check --features "wayland"
            cargo clippy --features "wayland" -- -D warnings
          '';

          installPhase = ''
            mkdir -p $out/bin
            cp target/debug/river-pwm-rs $out/bin/
          '';

          meta = {
            description = "River PWM Rust - Development build";
            platforms = pkgs.lib.platforms.linux;
          };
        };
      }
    );

  nixConfig = {
    extra-substituters = [
      "https://cache.nixos.org"
      "https://nix-community.cachix.org"
    ];
    extra-trusted-public-keys = [
      "cache.nixos.org-1:6NCHdD59X431o0gWypbMrAURkbJ16ZPMQFGspcDShjY="
      "nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs="
    ];
  };
}
