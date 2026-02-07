# Coding Patterns and Conventions

## File Naming Conventions

### Module Files
- **Pattern**: Lowercase with underscores (snake_case)
- **Examples**:
  - `main.rs` - Entry point
  - `game.rs` - Game module
  - `snake.rs` - Snake module
  - `drawing.rs` - Drawing utilities

### No Test Files
- No `_test.rs` suffix files
- No `tests/` directory
- No test modules in source files

## Module Organization Pattern

### File-Based Modules
Each functionality area is a separate file:
```rust
// src/main.rs
mod snake;    // Declares src/snake.rs as module
mod game;     // Declares src/game.rs as module
mod drawing;  // Declares src/drawing.rs as module
```

### Module Visibility
- **Default**: Most items are public (`pub`) for cross-module use
- **Private**: Internal structs like `Block` in snake.rs:29
- **Pattern**: Expose public API, hide implementation details

## Code Organization Patterns

### Constants at Top
All modules declare constants at the beginning:
```rust
// src/main.rs:14
const BACK_COLOR: Color = [0.204, 0.286, 0.369, 1.0];

// src/game.rs:8-13
const FOOD_COLOR: Color = [0.90, 0.49, 0.13, 1.0];
const BORDER_COLOR: Color = [0.741, 0.765, 0.78, 1.0];
const GAMEOVER_COLOR: Color = [0.91, 0.30, 0.24, 0.5];
const MOVING_PERIOD: f64 = 0.2;
const RESTART_TIME: f64 = 1.0;

// src/snake.rs:10
const SNAKE_COLOR: Color = [0.18, 0.80, 0.44, 1.0];

// src/drawing.rs:7
const BLOCK_SIZE: f64 = 25.0;
```

**Pattern**: Magic numbers and configuration values are extracted as named constants

### Struct-Based Encapsulation
Each entity is a struct with methods:
```rust
pub struct Game { /* fields */ }
impl Game { /* methods */ }

pub struct Snake { /* fields */ }
impl Snake { /* methods */ }
```

**Pattern**: Object-oriented style with data + behavior together

## Naming Conventions

### Functions
- **Pattern**: Snake case (lowercase with underscores)
- **Examples**:
  - `key_pressed()` - Event handlers
  - `move_forward()` - Actions
  - `check_eating()` - Validators/queries
  - `add_food()` - Mutators
  - `to_gui_coord()` - Converters

### Types
- **Pattern**: Pascal case (CapitalizedWords)
- **Examples**:
  - `Game` - Struct
  - `Snake` - Struct
  - `Block` - Struct (private)
  - `Direction` - Enum

### Constants
- **Pattern**: UPPER_SNAKE_CASE
- **Examples**:
  - `BACK_COLOR`
  - `MOVING_PERIOD`
  - `BLOCK_SIZE`

### Variables
- **Pattern**: Snake case
- **Examples**:
  - `window_settings`
  - `delta_time`
  - `food_exist`
  - `is_game_over`

## Method Patterns

### Constructor Pattern
```rust
pub fn new(param1: Type1, param2: Type2) -> Self {
    Self {
        field1: value1,
        field2: value2,
        // ...
    }
}
```
- Used in: `Game::new()`, `Snake::new()`

### Query Methods (Getters)
```rust
pub fn head_position(&self) -> (i32, i32)
pub fn head_direction(&self) -> Direction
```
- Return data without modification
- Take `&self` (immutable reference)

### Command Methods (Setters/Actions)
```rust
pub fn key_pressed(&mut self, key: Key)
pub fn move_forward(&mut self, dir: Option<Direction>)
```
- Modify internal state
- Take `&mut self` (mutable reference)

### Render Methods
```rust
pub fn draw(&self, con: &Context, g: &mut G2d)
```
- Take rendering context and graphics object
- Delegate to drawing utilities
- Immutable self reference

## Error Handling Patterns

### Option for Nullable Values
```rust
last_removed_block: Option<Block>
```
- Used for values that may not exist
- Pattern matched with `match` or checked with `is_some()`

### Unwrap for "Should Never Fail" Cases
```rust
let head_block = self.body.front().unwrap();  // src/snake.rs:104
let removed_blk = self.body.pop_back().unwrap();  // src/snake.rs:99
```
- Used when logic guarantees value exists
- **Note**: Could panic if assumptions violated (no defensive programming)

### Early Return for Invalid States
```rust
// src/game.rs:49-51
if self.is_game_over {
    return;
}

// src/game.rs:59
_ => return,  // Ignore non-arrow keys
```
- Guard clauses at function start
- Reduces nesting

### No Result Type Usage
- No error propagation with `?` operator
- No `Result<T, E>` return types
- Errors are implicit panics via `unwrap()`

## State Management Patterns

### Flags for State
```rust
is_game_over: bool  // src/game.rs:28
food_exist: bool    // src/game.rs:19
```
- Boolean flags for binary states

### Accumulator Pattern
```rust
waiting_time: f64  // src/game.rs:31
```
- Accumulate delta time
- Reset when threshold reached
- Used for periodic actions

### Last-Value Caching
```rust
last_removed_block: Option<Block>  // src/snake.rs:37
```
- Cache last removed tail
- Enables "undo" (restore on food eating)

## Data Flow Patterns

### Parameter Passing
- **Primitive types**: Pass by value (`i32`, `f64`, `bool`)
- **Structs**: Pass by reference (`&self`, `&Context`)
- **Mutable state**: Pass mutable reference (`&mut self`, `&mut G2d`)

### Return Patterns
- **Tuples for multiple values**: `(i32, i32)` for coordinates
- **Self for constructors**: `-> Snake`, `-> Game`
- **Unit type for commands**: Most methods return `()`

## Coordinate System Pattern

### Dual Coordinate Systems
```rust
// Game logic uses integers
x: i32, y: i32

// GUI uses floating point
gui_x: f64, gui_y: f64
```

**Conversion**: `to_gui_coord()` and `to_gui_coord_u32()` in drawing.rs

### Coordinate Representation
- **Tuples**: `(i32, i32)` for positions
- **Separate fields**: `x: i32, y: i32` in structs

## Collection Patterns

### LinkedList for Dynamic Sequences
```rust
body: LinkedList<Block>  // src/snake.rs:36
```
- Efficient head/tail operations
- Used for snake body (grow from head, shrink from tail)

### Iteration Pattern
```rust
for block in &self.body {  // src/snake.rs:64, 139
    // Process each block
}
```
- Borrow collection during iteration
- No index-based access

## Enum Patterns

### Simple Enum with Methods
```rust
pub enum Direction {
    Up, Down, Left, Right
}

impl Direction {
    pub fn opposite(&self) -> Direction { /* ... */ }
}
```

### Derived Traits
```rust
#[derive(Clone, Copy, PartialEq)]
pub enum Direction { /* ... */ }

#[derive(Debug, Clone)]
struct Block { /* ... */ }
```
- Automatic trait implementations
- Enables cloning, copying, comparison, debugging

## Match Pattern Usage

### Exhaustive Matching
```rust
// src/snake.rs:80-96
let new_block = match self.moving_direction {
    Direction::Up => Block { x: last_x, y: last_y - 1 },
    Direction::Down => Block { x: last_x, y: last_y + 1 },
    Direction::Left => Block { x: last_x - 1, y: last_y },
    Direction::Right => Block { x: last_x + 1, y: last_y }
};
```
- All variants covered
- No default case needed

### Option Matching
```rust
// src/snake.rs:71-73
match dir {
    Some(d) => self.moving_direction = d,
    None => {}
}
```
- Explicit handling of Some/None
- Empty block for no-op

## Magic Number Avoidance

Good practice observed: Most magic numbers extracted to constants.

**Example**: Block size, colors, timing constants all defined at module top.

## No Logging Pattern

- No logging framework used
- No debug prints in production code
- No trace/info/error levels

## No Comments for Simple Code

- Minimal inline comments
- Code is self-documenting through naming
- Comments only for clarification (e.g., src/game.rs:29-30)

## Summary

This codebase follows **clean, idiomatic Rust patterns**:
- Clear naming conventions
- Struct-based encapsulation
- Constants for configuration
- Early returns for guards
- Pattern matching for enums
- No defensive error handling (assumes correct usage)
