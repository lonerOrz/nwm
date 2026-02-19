{
  description = "NWM - A tiling window manager for River Wayland compositor (Rust)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };

        # NWM package
        nwm = pkgs.rustPlatform.buildRustPackage {
          pname = "nwm";
          version = "0.1.0";

          src = ./.;

          cargoLock.lockFile = ./Cargo.lock;

          buildInputs = with pkgs; [
            pkg-config
            udev
            wayland
            libxkbcommon
            libdrm
            libinput
            xwayland
          ];

          nativeBuildInputs = with pkgs; [
            pkg-config
          ];

          cargoBuildFlags = [
            "--features"
            "wayland"
          ];

          postInstall = ''
            install -Dm0644 resources/config.toml -t $out/resources
          '';

          meta = {
            description = "A tiling window manager for River Wayland compositor, written in Rust";
            homepage = "https://github.com/riverwm/river";
            license = pkgs.lib.licenses.isc;
            platforms = pkgs.lib.platforms.linux;
            mainProgram = "nwm";
          };
        };

        # Helper script to start river + nwm
        nwm-wrapper = pkgs.writeShellScriptBin "nwm" ''
          set -e

          # Turn on logging (can be overridden by RUST_LOG env var)
          export RUST_LOG="''${RUST_LOG:-nwm=info}"

          # Copy default config if user doesn't have one
          if [ ! -f "$HOME/.config/nwm/config.toml" ]; then
            mkdir -p "$HOME/.config/nwm"
            echo "Creating default configuration..."
            install -Dm0644 ${nwm}/resources/config.toml -t "$HOME/.config/nwm"
          fi

          # Detect if running in nested mode (inside another compositor)
          if [ -n "$WAYLAND_DISPLAY" ] || [ -n "$DISPLAY" ]; then
            echo "Starting River in nested mode..."
            exec ${pkgs.river-classic}/bin/river -c "${nwm}/bin/nwm"
          else
            # Running on bare metal - set keyboard layout
            export XKB_DEFAULT_LAYOUT="''${XKB_DEFAULT_LAYOUT:-us}"
            export XKB_DEFAULT_VARIANT="''${XKB_DEFAULT_VARIANT:-colemak}"
            export XKB_DEFAULT_OPTIONS="''${XKB_DEFAULT_OPTIONS:-terminate:ctrl_alt_bksp}"

            # Running on bare metal
            echo "Starting River..."
            ${pkgs.river-classic}/bin/river -c "exit 0" &
            RIVER_PID=$!

            # Wait for River to be ready
            for i in {1..30}; do
              if [ -n "$WAYLAND_DISPLAY" ] && [ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ]; then
                break
              fi
              sleep 0.5
            done

            ${nwm}/bin/nwm
            EXIT_CODE=$?

            kill $RIVER_PID 2>/dev/null || true
            wait $RIVER_PID 2>/dev/null || true

            exit $EXIT_CODE
          fi
        '';
      in
      {
        packages.default = nwm;
        packages.nwm = nwm-wrapper;
        packages.river = pkgs.river-classic;

        devShells.default = pkgs.mkShell {
          name = "nwm-shell";

          inputsFrom = [ nwm ];

          packages = with pkgs; [
            cargo
            rustc
            rust-analyzer
            rustfmt
            clippy
            cargo-watch
          ];

          RUST_BACKTRACE = "1";

          shellHook = ''
            export PATH="$HOME/.cargo/bin:$PATH"
            echo "=========================================="
            echo "NWM (River Window Manager) Development Shell"
            echo "=========================================="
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

        formatter = pkgs.nixfmt;
      }
    );
}
