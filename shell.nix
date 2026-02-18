{
  pkgs ? import <nixpkgs> { },
}:
pkgs.mkShell {
  name = "river-pwm-rs-shell";

  packages = with pkgs; [
    # Rust toolchain
    rustc
    cargo
    rust-analyzer
    rustfmt
    clippy

    # Wayland dependencies
    pkg-config
    libudev
    libwayland
    libwayland-client
    libxkbcommon
    libseat
    libgbm
    libinput
    xwayland

    # Additional tools
    git
  ];

  RUST_BACKTRACE = "1";
  RUSTFLAGS = "-D warnings";

  shellHook = ''
    echo "=========================================="
    echo "River PWM Rust Development Shell"
    echo "=========================================="
    echo ""
    echo "Commands:"
    echo "  cargo check       - Check compilation"
    echo "  cargo build      - Build"
    echo "  cargo fmt        - Format code"
    echo "  cargo clippy     - Run linter"
    echo ""
    echo "With Wayland:"
    echo "  cargo check --features wayland"
    echo "=========================================="
  '';
}
