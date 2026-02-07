# Entry Points and Execution Flow

## Application Entry Point

### `fn main()` - src/main.rs:16-51
The single entry point for the entire application.

**Responsibilities**:
1. Configure game dimensions (20x20 grid)
2. Initialize window with settings
3. Create game instance
4. Run event loop until window closes

**Execution Sequence**:
```rust
1. Define game dimensions: (20, 20)
2. Create WindowSettings with title "Rust Snake"
3. Set VSync to true (Linux compatibility)
4. Build PistonWindow
5. Create Game instance
6. Enter event loop (continues until ESC pressed or window closed)
```

## Event Loop Entry Point

### Event Loop - src/main.rs:33-50
The continuous game loop that processes all events.

**Event Types Handled**:

#### 1. Input Events (Keyboard Press)
```rust
if let Some(Button::Keyboard(key)) = event.press_args() {
    game.key_pressed(key);
}
```
- **Trigger**: Key press on keyboard
- **Destination**: `Game::key_pressed()`
- **Keys Handled**: Arrow keys (Up, Down, Left, Right)
- **Effect**: Changes snake direction (if valid)

#### 2. Render Events (Draw)
```rust
window.draw_2d(&event, |c, g, _| {
    clear(BACK_COLOR, g);
    game.draw(&c, g);
});
```
- **Trigger**: Frame render event from Piston
- **Destination**: `Game::draw()`
- **Effect**: Renders entire game state to window

#### 3. Update Events (Game Logic)
```rust
event.update(|arg| {
    game.update(arg.dt);
});
```
- **Trigger**: Update event from Piston (variable frequency)
- **Destination**: `Game::update()`
- **Parameter**: `arg.dt` (delta time in seconds)
- **Effect**: Advances game state (movement, collision detection, etc.)

## Module Entry Points

### Game Module - src/game.rs

#### `Game::new(width: i32, height: i32) -> Game` (line 35)
- **Called From**: src/main.rs:30
- **Purpose**: Initialize game state
- **Returns**: New Game instance with starting configuration

#### `Game::key_pressed(&mut self, key: Key)` (line 48)
- **Called From**: src/main.rs:37 (on keyboard press)
- **Purpose**: Handle player input
- **Effect**: Updates snake direction if valid move

#### `Game::draw(&self, con: &Context, g: &mut G2d)` (line 70)
- **Called From**: src/main.rs:42 (on render event)
- **Purpose**: Render game state
- **Delegates To**:
  - `Snake::draw()` (line 71)
  - `draw_block()` (line 75)
  - `draw_rectange()` (lines 79-82, 86)

#### `Game::update(&mut self, delta_time: f64)` (line 90)
- **Called From**: src/main.rs:48 (on update event)
- **Purpose**: Advance game state based on elapsed time
- **Delegates To**:
  - `Game::restart()` (line 96) - if game over
  - `Game::add_food()` (line 103) - if food eaten
  - `Game::update_snake()` (line 108) - periodic movement

### Snake Module - src/snake.rs

#### `Snake::new(init_x: i32, init_y: i32) -> Snake` (line 41)
- **Called From**:
  - src/game.rs:37 (game initialization)
  - src/game.rs:160 (game restart)
- **Purpose**: Create new snake at starting position
- **Initial State**: 3-block snake facing right

#### `Snake::draw(&self, con: &Context, g: &mut G2d)` (line 63)
- **Called From**: src/game.rs:71
- **Purpose**: Render snake body
- **Iterates**: All blocks in snake body

#### `Snake::move_forward(&mut self, dir: Option<Direction>)` (line 69)
- **Called From**: src/game.rs:151
- **Purpose**: Move snake one step in current/new direction
- **Effect**:
  - Adds new head block
  - Removes tail block
  - Saves removed block for potential restoration

### Drawing Module - src/drawing.rs

#### `draw_block(color: Color, x: i32, y: i32, con: &Context, g: &mut G2d)` (line 17)
- **Called From**:
  - src/snake.rs:65 (drawing snake blocks)
  - src/game.rs:75 (drawing food)
- **Purpose**: Render single game block
- **Converts**: Game coordinates → GUI pixel coordinates

#### `draw_rectange(...)` (line 25)
- **Called From**: src/game.rs:79-82, 86 (drawing borders and overlays)
- **Purpose**: Render rectangular regions
- **Uses**: Same coordinate conversion as `draw_block()`

## Initialization Sequence

```
1. main()
   ├─→ 2. WindowSettings::new()
   ├─→ 3. window_settings.set_vsync(true)
   ├─→ 4. window_settings.build()
   ├─→ 5. Game::new(20, 20)
   │      └─→ Snake::new(2, 2)
   │          └─→ Create 3 initial blocks
   └─→ 6. Event Loop
       ├─→ Input: event.press_args() → game.key_pressed()
       ├─→ Render: window.draw_2d() → game.draw() → snake.draw()
       └─→ Update: event.update() → game.update()
```

## Exit Conditions

1. **User closes window**: Event loop naturally ends
2. **ESC key pressed**: `exit_on_esc(true)` setting (src/main.rs:21)
3. **No programmatic exit conditions**: Game restarts automatically after game over

## No CLI Entry Points

- No command-line argument parsing
- No CLI subcommands
- Single execution mode (run game)

## No API Entry Points

- No HTTP endpoints
- No WebSocket handlers
- No RPC interfaces
- Pure desktop application

## No Event Handlers (Custom)

- No custom event system
- All events handled through Piston's event loop
- No message passing or pub/sub patterns
