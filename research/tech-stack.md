# Technology Stack

## Programming Language

### Rust
- **Edition**: Not explicitly specified (defaults to 2015 or 2018 based on Cargo version)
- **Usage**: Primary and only language in the project
- **Features Used**:
  - Ownership and borrowing
  - Pattern matching
  - Traits (Clone, Copy, PartialEq, Debug)
  - Generics (LinkedList<Block>)
  - Option type for null safety
  - Destructuring and tuple returns

## External Dependencies (Production)

### piston_window 0.123.0
- **Purpose**: Game engine and windowing framework
- **Components Used**:
  - `WindowSettings`: Window configuration
  - `PistonWindow`: Main window type
  - Event loop (`window.next()`)
  - Input handling (`Button::Keyboard`, `Key` enum)
  - 2D graphics (`draw_2d`, `G2d`, `Context`)
  - Rendering primitives (`rectangle`, `clear`)
  - Type definitions (`Color`, `types::Color`)
- **Features**:
  - VSync support
  - Exit on ESC key
  - Update events with delta time
  - Press/release event handling

### rand 0.8
- **Purpose**: Random number generation
- **Components Used**:
  - `thread_rng()`: Thread-local random number generator
  - `Rng::gen_range()`: Generate random integers in range
- **Usage Context**: Random food position spawning (src/game.rs:133-141)

## Standard Library Dependencies

### std::collections::LinkedList
- **Purpose**: Snake body data structure
- **Location**: src/snake.rs:2
- **Operations Used**:
  - `push_front()`: Add new head block
  - `pop_back()`: Remove tail block
  - `push_back()`: Restore tail when eating
  - Iteration for rendering and collision detection

## Build Tools

### Cargo
- **Version**: Not specified in project files
- **Manifest**: Cargo.toml
- **Lock File**: Cargo.lock (present)
- **Commands Used**:
  - `cargo run`: Build and run (documented in README)
  - `cargo build`: Implicit for compilation

## Development Environment Requirements

### Rust Toolchain
- **Installation**: Via rustup (recommended in README)
- **Source**: https://www.rust-lang.org/tools/install
- **Components**: rustc (compiler), cargo (build tool)

## Platform Support

### Target Platforms
- **Primary**: Cross-platform (Windows, macOS, Linux)
- **Linux-Specific**: VSync setting explicitly added for Linux compatibility (src/main.rs:24)
- **Graphics Backend**: OpenGL (via Piston)

## No Testing Framework

**Notable Absence**: No testing dependencies present
- No `dev-dependencies` section in Cargo.toml
- No test framework installed
- Project has no unit tests or integration tests

## No Additional Build Dependencies

- No build scripts (`build.rs`)
- No procedural macros
- No custom build dependencies
- No workspace configuration

## Version Compatibility Notes

### Dependency Versions
- **piston_window**: Fixed at 0.123.0
- **rand**: Caret requirement `0.8` (allows 0.8.x updates)

### Extern Crate Syntax
- Uses old-style `extern crate` declarations (src/main.rs:1-2)
- **Note**: Modern Rust (2018 edition+) typically doesn't require this
- Suggests codebase may target older Rust edition

## Graphics Technology

### Rendering Pipeline
- **API**: Piston's 2D graphics abstraction
- **Backend**: OpenGL (via piston_window)
- **Rendering Style**: Immediate mode (redraw each frame)
- **Coordinate System**: Custom game grid mapped to pixel coordinates

## No Web/Network Stack

- No web frameworks
- No network libraries
- No serialization libraries (serde, etc.)
- Purely local, single-player game

## Summary

This is a **minimal, focused tech stack** for a simple game:
- Core language: Rust
- Game engine: Piston
- Random generation: rand
- No testing, no networking, no persistence
