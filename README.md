# River PWM Rust

A tiling window manager for the [River Wayland compositor](https://github.com/riverwm/river), written in Rust.

This is a port of [river-pwm](https://github.com/pinpox/river-pwm) from Python to Rust.

## Features

- **Multiple Layouts**: Tile, Grid, Monocle, Three Column
- **Workspaces**: 9 virtual workspaces per output
- **Key Bindings**: Configurable keyboard shortcuts
- **Multi-Output**: Full support for multiple monitors
- **IPC Support**: i3-compatible IPC for external tools

## Installation

### Using Nix Flakes (Recommended)

```bash
# Enter development shell with all dependencies
nix develop

# Build with Wayland support
nix build .#default

# Run the binary
./result/bin/river-pwm-rs
```

### From Source

```bash
# Clone and enter directory
cd river-pwm-rs

# With Nix
nix develop
cargo build --features wayland

# Or manually install dependencies and build
cargo build --features wayland
```

## Dependencies

- Rust 1.85+
- libwayland-client
- libxkbcommon
- libseat
- libudev
- libgbm
- libinput
- xwayland

## Development

### Using Flakes

```bash
# Development shell with all tools
nix develop

# Run checks
cargo check --features wayland
cargo fmt --all
cargo clippy --features wayland

# Run tests
cargo test --features wayland
```

### Non-Nix Systems

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install dependencies (Debian/Ubuntu)
sudo apt install libwayland-dev libxkbcommon-dev libseat-dev \
  libudev-dev libgbm-dev libinput-dev xwayland

# Build
cargo build --features wayland
```

## Project Structure

```
river-pwm-rs/
├── Cargo.toml              # Rust dependencies
├── flake.nix              # Nix flake configuration
├── shell.nix              # Non-flake Nix shell
├── src/
│   ├── main.rs            # WindowManager core
│   ├── bindings/          # Keyboard/mouse bindings
│   ├── event.rs          # Pub/sub event system
│   ├── event_loop.rs     # calloop event loop
│   ├── ipc.rs           # i3-compatible IPC
│   ├── layouts/          # Layout algorithms
│   ├── objects.rs        # Window/Output/Seat types
│   ├── protocol.rs       # Protocol types
│   ├── river.rs         # River protocol integration
│   ├── river_protocol.rs # River protocol bindings
│   └── wayland.rs       # Wayland connection
```

## Key Bindings

Default bindings (using Alt as modifier):

| Binding | Action |
|---------|--------|
| `Alt+Return` | Spawn terminal |
| `Alt+D` | Spawn launcher |
| `Alt+Q` | Close window |
| `Alt+J/K` | Focus next/prev |
| `Alt+Space` | Cycle layout |
| `Alt+1-9` | Switch workspace |

## Configuration

Create a `river-pwm-rs.toml` config file:

```toml
# Terminal emulator
terminal = "foot"

# Application launcher
launcher = "fuzzel"

# Gap between windows
gap = 4

# Border width
border_width = 2

# Layouts to cycle through
layouts = ["tile", "grid", "monocle"]
```

## Architecture

The window manager follows an event-driven architecture:

```
Wayland Event → Event Loop → Event Bus → Handlers → Actions
```

### State Machine

River uses a MANAGE/RENDER state machine:
1. **Manage Start**: Propose window dimensions
2. **Manage Finish**: Commit management
3. **Render Start**: Position windows, set borders
4. **Render Finish**: Commit render

## License

ISC License
