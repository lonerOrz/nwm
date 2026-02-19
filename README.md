# NWM

A tiling window manager for the [River Wayland compositor](https://github.com/riverwm/river), written in Rust.

## Features

- **Multiple Layouts**: Tile, Grid, Monocle, Three Column, Centered Master, Tabbed
- **Workspaces**: 9 virtual workspaces per output
- **Key Bindings**: Configurable keyboard shortcuts
- **Multi-Output**: Full support for multiple monitors
- **IPC Support**: i3-compatible IPC for external tools
- **Decorations**: Customizable window decorations and borders

## Installation

### Using Nix Flakes (Recommended)

```bash
# Enter development shell with all dependencies
nix develop

# Build with Wayland support
nix build .#default

# Run the binary
./result/bin/nwm
```

### From Source

```bash
# Clone and enter directory
cd nwm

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
nwm/
├── Cargo.toml              # Rust dependencies
├── flake.nix              # Nix flake configuration
├── shell.nix              # Non-flake Nix shell
├── src/
│   ├── main.rs            # Entry point
│   ├── lib.rs             # Library root
│   ├── config.rs          # Configuration
│   ├── compositor.rs      # Wayland compositor
│   ├── seat.rs            # Input seat
│   ├── output.rs          # Display output
│   ├── window.rs          # Window management
│   ├── layout/
│   │   ├── mod.rs         # Layout trait & implementations
│   │   ├── tile.rs        # Tile layout
│   │   ├── grid.rs        # Grid layout
│   │   ├── monocle.rs     # Monocle layout
│   │   └── three_col.rs   # Three column layout
│   ├── xkb.rs             # Keyboard handling
│   ├── cursor.rs          # Cursor management
│   └── command.rs         # IPC commands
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
| `Alt+Shift+1-9` | Move window to workspace |
| `Alt+Shift+J/K` | Swap windows |
| `Alt+H/L` | Decrease/increase master area |

## Configuration

NWM uses a TOML configuration file. The configuration is loaded from:

1. `~/.config/nwm/config.toml` (user configuration)
2. Built-in defaults (if no user config exists)

### Default Configuration

A default configuration file is provided. On first run, NWM will use the built-in defaults.

To create a user configuration file with all default values:

```bash
mkdir -p ~/.config/nwm
cp /path/to/nwm/resources/config.toml ~/.config/nwm/config.toml
```

### Configuration Options

```toml
# Terminal emulator command
terminal = "foot"

# Application launcher command
launcher = "fuzzel"

# Gap between windows in pixels
gap = 4

# Border width in pixels
border_width = 2

# Number of workspaces
workspaces = 9

# Layouts to cycle through
layouts = ["tile", "grid", "monocle", "three-column", "centered-master", "tabbed"]

# Colors (RGBA format)
[colors]
unfocused = [0x4C, 0x4C, 0x4C, 0xFF]
focused = [0x52, 0x94, 0xE2, 0xFF]
urgent = [0xFF, 0x55, 0x55, 0xFF]
background = [0x1E, 0x1E, 0x1E, 0xFF]

# Decoration settings
[decoration]
border_width = 2
border_radius = 0
title_height = 24
font_family = "sans-serif"
font_size = 12
show_title = true

# Behavior settings
[behavior]
focus_follows_mouse = true
mouse_follows_focus = false
```

## Architecture

The window manager follows an event-driven architecture using [calloop](https://github.com/Smithay/calloop):

```
Wayland → EventLoop → Handler → Action → Wayland
```

### Core Components

- **Compositor**: Manages Wayland connection and global objects
- **Seat**: Handles keyboard and pointer input
- **Output**: Represents display monitors
- **Window**: Client window management
- **Layout**: Window arrangement algorithms

### State Machine

River uses a MANAGE/RENDER state machine:
1. **Manage Start**: Propose window dimensions
2. **Manage Finish**: Commit management
3. **Render Start**: Position windows, set borders
4. **Render Finish**: Commit render

## License

ISC License
