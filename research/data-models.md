# Data Models and Structures

## Core Data Types

### Direction Enum (src/snake.rs:12-26)

```rust
#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Up, Down, Left, Right
}
```

**Purpose**: Represents snake movement direction

**Traits**:
- `Clone`: Can create copies of direction values
- `Copy`: Automatically copied (not moved) on assignment
- `PartialEq`: Can compare directions for equality

**Methods**:
- `opposite(&self) -> Direction`: Returns opposite direction

**Usage**:
- Snake movement direction (src/snake.rs:35)
- Input mapping from keyboard keys (src/game.rs:53-60)
- Direction validation (prevent 180° turns)

---

### Block Struct (src/snake.rs:28-32)

```rust
#[derive(Debug, Clone)]
struct Block {
    x: i32,
    y: i32
}
```

**Purpose**: Represents a single segment of the snake body

**Visibility**: Private to snake module

**Traits**:
- `Debug`: Can be printed with `{:?}` formatter
- `Clone`: Can create deep copies

**Fields**:
- `x: i32` - Horizontal position in game grid
- `y: i32` - Vertical position in game grid

**Usage**:
- Elements in `LinkedList<Block>` for snake body
- Cached as `last_removed_block` for growth mechanic

---

### Snake Struct (src/snake.rs:34-38)

```rust
pub struct Snake {
    moving_direction: Direction,
    body: LinkedList<Block>,
    last_removed_block: Option<Block>
}
```

**Purpose**: Represents the player-controlled snake entity

**Fields**:

#### `moving_direction: Direction`
- Current direction of snake movement
- Updated on valid input
- Used to calculate next head position

#### `body: LinkedList<Block>`
- Ordered collection of snake segments
- Front = head (newest)
- Back = tail (oldest)
- Grows/shrinks dynamically

#### `last_removed_block: Option<Block>`
- Caches tail block removed during movement
- Enables growth when food is eaten
- `None` only on initialization, `Some` after first move

**Initial State** (src/snake.rs:41-60):
- 3 blocks in horizontal line
- Starting position: `(init_x, init_y)` to `(init_x + 2, init_y)`
- Initial direction: `Right`

**Methods** (Public API):
- `new(init_x: i32, init_y: i32) -> Snake` - Constructor
- `draw(&self, con: &Context, g: &mut G2d)` - Render all blocks
- `move_forward(&mut self, dir: Option<Direction>)` - Move one step
- `head_position(&self) -> (i32, i32)` - Get head coordinates
- `head_direction(&self) -> Direction` - Get current direction
- `next_head_position(&self, dir: Option<Direction>) -> (i32, i32)` - Preview next position
- `restore_last_removed(&mut self)` - Add tail back (for growth)
- `is_overlap_except_tail(&self, x: i32, y: i32) -> bool` - Collision detection

---

### Game Struct (src/game.rs:15-32)

```rust
pub struct Game {
    snake: Snake,

    // Food
    food_exist: bool,
    food_x: i32,
    food_y: i32,

    // Game Space
    width: i32,
    height: i32,

    // Game state
    is_game_over: bool,
    waiting_time: f64,
}
```

**Purpose**: Manages game state, rules, and entities

**Fields**:

#### Snake Management
- `snake: Snake` - The player's snake instance

#### Food State
- `food_exist: bool` - Whether food is currently on board
- `food_x: i32` - Horizontal position of food
- `food_y: i32` - Vertical position of food

#### Game Space
- `width: i32` - Board width (in blocks)
- `height: i32` - Board height (in blocks)
- **Default**: 20x20 (set in main.rs:17)

#### Game State
- `is_game_over: bool` - Whether snake has died
- `waiting_time: f64` - Dual-purpose accumulator:
  - When running: time since last movement
  - When game over: time since death

**Initial State** (src/game.rs:35-46):
- Snake at (2, 2)
- Food at (5, 3)
- Not game over
- Waiting time = 0.0

**Methods** (Public API):
- `new(width: i32, height: i32) -> Game` - Constructor
- `key_pressed(&mut self, key: Key)` - Handle input
- `draw(&self, con: &Context, g: &mut G2d)` - Render game
- `update(&mut self, delta_time: f64)` - Advance game state

**Private Methods**:
- `check_eating(&mut self)` - Detect food collision
- `check_if_the_snake_alive(&self, dir: Option<Direction>) -> bool` - Collision detection
- `add_food(&mut self)` - Spawn new food at random position
- `update_snake(&mut self, dir: Option<Direction>)` - Move snake and check collisions
- `restart(&mut self)` - Reset game to initial state

---

## External Types

### Piston Window Types

#### Color Type
```rust
use piston_window::types::Color;
// Type alias: [f32; 4] representing RGBA
```

**Usage**: All color constants
- `BACK_COLOR`, `FOOD_COLOR`, `BORDER_COLOR`, etc.
- Format: `[red, green, blue, alpha]` (0.0 to 1.0)

#### Context and G2d
```rust
use piston_window::{Context, G2d};
```
- `Context`: Rendering transformation context
- `G2d`: 2D graphics backend
- Passed to all `draw()` methods

#### Key Enum
```rust
use piston_window::Key;
```
- Keyboard key identifiers
- Used: `Key::Up`, `Key::Down`, `Key::Left`, `Key::Right`

---

## Data Relationships

### Composition Hierarchy
```
Game
├── Snake
│   └── LinkedList<Block>
│       └── Block (x, y)
└── Food (x, y, exist)
```

### Ownership Model
- `Game` **owns** `Snake`
- `Snake` **owns** `LinkedList<Block>`
- `LinkedList` **owns** all `Block` instances
- No shared ownership (no `Rc`/`Arc`)
- No lifetime parameters (all owned data)

---

## Coordinate System

### Game Coordinates
- **Type**: `i32` (signed integers)
- **Range**:
  - X: `0` to `width - 1`
  - Y: `0` to `height - 1`
- **Origin**: Top-left corner (0, 0)
- **Border**: Outer edge blocks (collision zone)

### GUI Coordinates
- **Type**: `f64` (floating point) or `u32` (unsigned integer)
- **Conversion**: `gui_coord = game_coord * BLOCK_SIZE`
- **BLOCK_SIZE**: 25.0 pixels
- **Functions**:
  - `to_gui_coord(game_coord: i32) -> f64` (src/drawing.rs:9)
  - `to_gui_coord_u32(game_coord: i32) -> u32` (src/drawing.rs:13)

### Coordinate Representation Patterns
- **Tuples**: `(i32, i32)` for temporary positions
- **Separate fields**: `x: i32, y: i32` in structs

---

## State Machines

### Game State
```
Running → (collision) → Game Over → (1 second) → Restart → Running
```

**States**:
- **Running**: `is_game_over == false`
- **Game Over**: `is_game_over == true`

**Transitions**:
- `Running → Game Over`: Snake hits wall or self
- `Game Over → Running`: After `RESTART_TIME` (1.0s)

### Food State
```
Exists → (eaten) → Not Exists → (spawned) → Exists
```

**States**:
- **Exists**: `food_exist == true`, position valid
- **Not Exists**: `food_exist == false`

**Transitions**:
- `Exists → Not Exists`: Snake head overlaps food
- `Not Exists → Exists`: Random spawn in empty position

---

## Constants as Configuration

### Timing Constants (src/game.rs:12-13)
```rust
const MOVING_PERIOD: f64 = 0.2;   // seconds between moves
const RESTART_TIME: f64 = 1.0;     // seconds before restart
```

### Color Constants
```rust
// src/main.rs:14
const BACK_COLOR: Color = [0.204, 0.286, 0.369, 1.0];

// src/game.rs:8-10
const FOOD_COLOR: Color = [0.90, 0.49, 0.13, 1.0];      // Orange
const BORDER_COLOR: Color = [0.741, 0.765, 0.78, 1.0];  // Gray
const GAMEOVER_COLOR: Color = [0.91, 0.30, 0.24, 0.5];  // Red (50% opacity)

// src/snake.rs:10
const SNAKE_COLOR: Color = [0.18, 0.80, 0.44, 1.0];     // Green
```

### Drawing Constants (src/drawing.rs:7)
```rust
const BLOCK_SIZE: f64 = 25.0;  // pixels per game block
```

---

## No Database Schema

- No persistent storage
- No serialization/deserialization
- All data in memory
- State resets on application close

---

## No Configuration Schema

- No config files
- No command-line arguments
- All configuration hard-coded as constants
- Window size derived from game dimensions

---

## Type Safety Notes

### Strong Typing
- Distinct types for `Block` (private), `Snake`, `Game`
- Type system prevents mixing coordinates and colors
- No stringly-typed data

### No Dynamic Typing
- No `Any` trait usage
- No dynamic dispatch (trait objects)
- All types known at compile time

### Minimal Null Representation
- `Option<Block>` for potentially missing data
- No null pointers
- Rust's type system enforces null safety
