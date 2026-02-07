# Architecture

## System Overview

rust-snake is a classic Snake game implementation written in Rust. The game features a snake that moves around a bordered playing field, eating food to grow longer while avoiding collisions with walls and its own body.

## Architectural Pattern

The codebase follows a **modular, entity-component pattern** with clear separation of concerns:

- **Game Loop Architecture**: Uses the Piston game engine's event loop pattern
- **Entity Encapsulation**: Each game entity (Snake, Game) is self-contained
- **Rendering Separation**: Drawing logic is isolated from game logic

## Core Components

### 1. Main (`src/main.rs`)
- **Responsibility**: Application entry point and game loop orchestration
- **Functions**:
  - Window initialization and configuration
  - Event loop management
  - Input event handling (keyboard)
  - Render loop coordination
  - Update loop coordination

### 2. Game (`src/game.rs`)
- **Responsibility**: Game state management and game logic
- **Functions**:
  - Snake instance management
  - Food spawning and collision detection
  - Game-over detection and restart logic
  - Boundary checking
  - Game timing and update cycles
  - Border rendering

### 3. Snake (`src/snake.rs`)
- **Responsibility**: Snake entity behavior and state
- **Functions**:
  - Snake body management (LinkedList of blocks)
  - Movement logic and direction handling
  - Self-collision detection
  - Head position tracking
  - Growth mechanism (restore last removed block)

### 4. Drawing (`src/drawing.rs`)
- **Responsibility**: Coordinate translation and rendering utilities
- **Functions**:
  - Game coordinate to GUI coordinate conversion
  - Block rendering
  - Rectangle rendering for borders and overlays

## Data Flow

```
User Input (Arrow Keys)
    ↓
main.rs (Event Loop)
    ↓
Game::key_pressed()
    ↓
Game::update_snake()
    ↓
Snake::move_forward()
    ↓
Game::check_eating() / Game::check_if_the_snake_alive()
    ↓
Game::draw() → Snake::draw()
    ↓
drawing.rs utilities
    ↓
Window Rendering (Piston)
```

## Update Cycle

1. **Input Phase**: Keyboard events captured and passed to Game
2. **Update Phase**: Delta time accumulation, periodic snake movement (every 0.2s)
3. **Collision Phase**: Check for food eating, wall collision, self-collision
4. **Render Phase**: Clear screen, draw snake, food, borders, and game-over overlay

## Timing System

- **MOVING_PERIOD**: 0.2 seconds between automatic snake movements
- **RESTART_TIME**: 1.0 second delay before restarting after game over
- Uses delta time accumulation for frame-rate independent timing

## State Management

Game state is centralized in the `Game` struct:
- Snake instance
- Food position and existence flag
- Game dimensions (width, height)
- Game-over flag
- Waiting time accumulator

## External Dependencies

- **piston_window**: Game window, rendering, and event handling
- **rand**: Random food position generation

## Design Decisions

1. **LinkedList for Snake Body**: Efficient head insertion and tail removal
2. **Grid-based Coordinates**: Integer coordinates for game logic, converted to pixels for rendering
3. **Immediate Mode Rendering**: Re-draw entire scene each frame
4. **Single-threaded**: All game logic runs on main thread via event loop
5. **No Persistence**: Game state is not saved between sessions
