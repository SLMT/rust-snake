# Implementation Plan: Level System with Obstacles

## Overview

This document provides detailed implementation guidance for adding the level system with obstacles feature to rust-snake, based on comprehensive codebase research.

---

## Phase 1: Foundation - New Data Structures

### 1.1 Create `src/levels.rs`

**Purpose**: Define obstacle data structures and level configurations

**New Structures**:

```rust
use piston_window::types::Color;

// Obstacle color constant
const OBSTACLE_COLOR: Color = [0.5, 0.5, 0.5, 1.0]; // Gray

#[derive(Debug, Clone)]
pub struct Obstacle {
    pub x: i32,
    pub y: i32,
}

pub struct Level {
    pub number: u32,
    pub obstacles: Vec<Obstacle>,
    pub food_required: u32,
}

impl Level {
    pub fn new(number: u32, obstacles: Vec<Obstacle>, food_required: u32) -> Level {
        Level {
            number,
            obstacles,
            food_required,
        }
    }
}
```

**Level Definitions** (5 example levels):

```rust
pub fn get_level(level_num: u32) -> Level {
    match level_num {
        1 => Level::new(1, vec![], 5), // Empty board

        2 => Level::new(2, vec![
            // Single vertical wall in center
            Obstacle { x: 10, y: 5 },
            Obstacle { x: 10, y: 6 },
            Obstacle { x: 10, y: 7 },
            Obstacle { x: 10, y: 8 },
        ], 5),

        3 => Level::new(3, vec![
            // L-shaped obstacle
            Obstacle { x: 7, y: 7 },
            Obstacle { x: 8, y: 7 },
            Obstacle { x: 9, y: 7 },
            Obstacle { x: 9, y: 8 },
            Obstacle { x: 9, y: 9 },
        ], 6),

        4 => Level::new(4, vec![
            // Cross pattern
            Obstacle { x: 10, y: 8 },
            Obstacle { x: 10, y: 9 },
            Obstacle { x: 10, y: 10 },
            Obstacle { x: 10, y: 11 },
            Obstacle { x: 8, y: 10 },
            Obstacle { x: 9, y: 10 },
            Obstacle { x: 11, y: 10 },
            Obstacle { x: 12, y: 10 },
        ], 7),

        5 => Level::new(5, vec![
            // Four corners
            Obstacle { x: 5, y: 5 },
            Obstacle { x: 5, y: 6 },
            Obstacle { x: 6, y: 5 },

            Obstacle { x: 14, y: 5 },
            Obstacle { x: 14, y: 6 },
            Obstacle { x: 13, y: 5 },

            Obstacle { x: 5, y: 14 },
            Obstacle { x: 5, y: 13 },
            Obstacle { x: 6, y: 14 },

            Obstacle { x: 14, y: 14 },
            Obstacle { x: 14, y: 13 },
            Obstacle { x: 13, y: 14 },
        ], 8),

        // Level wraps back to 1 after completing all levels
        _ => get_level(((level_num - 1) % 5) + 1),
    }
}
```

**Integration Point**: Add to `src/main.rs:4`
```rust
mod levels;
```

---

## Phase 2: Extend Game State

### 2.1 Modify `src/game.rs` - Game Struct

**Location**: Line 15-32

**Add New Fields**:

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

    // NEW: Level system fields
    current_level: u32,
    obstacles: Vec<Obstacle>,
    score: u32,
    foods_eaten_this_level: u32,
    is_transitioning: bool,
    transition_time: f64,
}
```

**Add Import** at top of file (line 6):
```rust
use levels::{get_level, Obstacle};
```

**Add Constants** (after line 13):
```rust
const LEVEL_TRANSITION_TIME: f64 = 2.0; // seconds
const POINTS_PER_FOOD: u32 = 10;
const OBSTACLE_COLOR: Color = [0.5, 0.5, 0.5, 1.0];
```

### 2.2 Modify `Game::new()` Constructor

**Location**: Line 35-46

**Update to**:
```rust
pub fn new(width: i32, height: i32) -> Game {
    let level = get_level(1);
    Game {
        snake: Snake::new(2, 2),
        waiting_time: 0.0,
        food_exist: true,
        food_x: 5,
        food_y: 3,
        width: width,
        height: height,
        is_game_over: false,

        // Level system initialization
        current_level: 1,
        obstacles: level.obstacles,
        score: 0,
        foods_eaten_this_level: 0,
        is_transitioning: false,
        transition_time: 0.0,
    }
}
```

---

## Phase 3: Obstacle Rendering

### 3.1 Extend `src/drawing.rs`

**Add New Function** (after line 31):

```rust
pub fn draw_obstacles(obstacles: &Vec<Obstacle>, con: &Context, g: &mut G2d) {
    for obstacle in obstacles {
        draw_block(OBSTACLE_COLOR, obstacle.x, obstacle.y, con, g);
    }
}
```

**Add Import** at top (line 2):
```rust
use levels::Obstacle;
```

**Add Constant** (after line 7):
```rust
const OBSTACLE_COLOR: Color = [0.5, 0.5, 0.5, 1.0];
```

### 3.2 Modify `Game::draw()`

**Location**: src/game.rs line 70-88

**Update to include obstacles**:

```rust
pub fn draw(&self, con: &Context, g: &mut G2d) {
    self.snake.draw(con, g);

    // Draw the food
    if self.food_exist {
        draw_block(FOOD_COLOR, self.food_x, self.food_y, con, g);
    }

    // NEW: Draw obstacles
    for obstacle in &self.obstacles {
        draw_block(OBSTACLE_COLOR, obstacle.x, obstacle.y, con, g);
    }

    // Draw the border
    draw_rectange(BORDER_COLOR, 0, 0, self.width, 1, con, g);
    draw_rectange(BORDER_COLOR, 0, self.height - 1, self.width, 1, con, g);
    draw_rectange(BORDER_COLOR, 0, 0, 1, self.height, con, g);
    draw_rectange(BORDER_COLOR, self.width - 1, 0, 1, self.height, con, g);

    // Draw a game-over rectangle
    if self.is_game_over {
        draw_rectange(GAMEOVER_COLOR, 0, 0, self.width, self.height, con, g);
    }

    // NEW: Draw level transition overlay
    if self.is_transitioning {
        draw_rectange([0.2, 0.5, 0.8, 0.5], 0, 0, self.width, self.height, con, g);
    }
}
```

---

## Phase 4: Obstacle Collision Detection

### 4.1 Add Helper Method to Game

**Add New Method** to `src/game.rs` (after line 130):

```rust
fn check_obstacle_collision(&self, x: i32, y: i32) -> bool {
    for obstacle in &self.obstacles {
        if obstacle.x == x && obstacle.y == y {
            return true;
        }
    }
    false
}
```

### 4.2 Modify `check_if_the_snake_alive()`

**Location**: src/game.rs line 120-130

**Update to**:

```rust
fn check_if_the_snake_alive(&self, dir: Option<Direction>) -> bool {
    let (next_x, next_y) = self.snake.next_head_position(dir);

    // Check if the snake hits itself
    if self.snake.is_overlap_except_tail(next_x, next_y) {
        return false;
    }

    // NEW: Check if snake hits an obstacle
    if self.check_obstacle_collision(next_x, next_y) {
        return false;
    }

    // Check if the snake overlaps with the border
    next_x > 0 && next_y > 0 && next_x < self.width - 1 && next_y < self.height - 1
}
```

### 4.3 Modify `add_food()` to Avoid Obstacles

**Location**: src/game.rs line 132-147

**Update to**:

```rust
fn add_food(&mut self) {
    let mut rng = thread_rng();

    // Decide the position of the new food
    let mut new_x = rng.gen_range(1..(self.width - 1));
    let mut new_y = rng.gen_range(1..(self.height - 1));

    // NEW: Avoid snake AND obstacles
    while self.snake.is_overlap_except_tail(new_x, new_y)
       || self.check_obstacle_collision(new_x, new_y) {
        new_x = rng.gen_range(1..(self.width - 1));
        new_y = rng.gen_range(1..(self.height - 1));
    }

    // Add the new food
    self.food_x = new_x;
    self.food_y = new_y;
    self.food_exist = true;
}
```

---

## Phase 5: Level Progression Logic

### 5.1 Modify `check_eating()` to Track Score

**Location**: src/game.rs line 112-118

**Update to**:

```rust
fn check_eating(&mut self) {
    let (head_x, head_y): (i32, i32) = self.snake.head_position();
    if self.food_exist && self.food_x == head_x && self.food_y == head_y {
        self.food_exist = false;
        self.snake.restore_last_removed();

        // NEW: Track score and level progress
        self.score += POINTS_PER_FOOD * self.current_level;
        self.foods_eaten_this_level += 1;

        // Check if level is complete
        let level = get_level(self.current_level);
        if self.foods_eaten_this_level >= level.food_required {
            self.start_level_transition();
        }
    }
}
```

### 5.2 Add Level Transition Methods

**Add New Methods** to `src/game.rs` (after line 157):

```rust
fn start_level_transition(&mut self) {
    self.is_transitioning = true;
    self.transition_time = 0.0;
}

fn load_next_level(&mut self) {
    self.current_level += 1;
    let level = get_level(self.current_level);

    self.obstacles = level.obstacles;
    self.foods_eaten_this_level = 0;
    self.is_transitioning = false;
    self.transition_time = 0.0;

    // Reset snake to starting position
    self.snake = Snake::new(2, 2);

    // Spawn new food
    self.food_exist = false;
}
```

### 5.3 Modify `update()` to Handle Transitions

**Location**: src/game.rs line 90-110

**Update to**:

```rust
pub fn update(&mut self, delta_time: f64) {
    self.waiting_time += delta_time;

    // If the game is over
    if self.is_game_over {
        if self.waiting_time > RESTART_TIME {
            self.restart();
        }
        return;
    }

    // NEW: Handle level transition
    if self.is_transitioning {
        self.transition_time += delta_time;
        if self.transition_time > LEVEL_TRANSITION_TIME {
            self.load_next_level();
        }
        return; // Don't update game during transition
    }

    // Check if the food still exists
    if !self.food_exist {
        self.add_food();
    }

    // Move the snake
    if self.waiting_time > MOVING_PERIOD {
        self.update_snake(None);
    }
}
```

### 5.4 Modify `restart()` to Reset Level System

**Location**: src/game.rs line 159-166

**Update to**:

```rust
fn restart(&mut self) {
    self.snake = Snake::new(2, 2);
    self.waiting_time = 0.0;
    self.food_exist = true;
    self.food_x = 5;
    self.food_y = 3;
    self.is_game_over = false;

    // NEW: Reset level system
    self.current_level = 1;
    let level = get_level(1);
    self.obstacles = level.obstacles;
    self.score = 0;
    self.foods_eaten_this_level = 0;
    self.is_transitioning = false;
    self.transition_time = 0.0;
}
```

---

## Phase 6: Text Rendering (Score & Level Display)

### 6.1 Research piston_window Text API

**Note**: piston_window doesn't have built-in text rendering. Two options:

**Option A: Skip text for MVP**
- Use colored overlays to indicate level transitions
- Score tracking works internally without display

**Option B: Add text dependency**
- Add `piston_window` text features
- Or use external crate like `gfx_text` or `rusttype`

**Recommendation**: Start with **Option A** for MVP, add text in Phase 7 (optional enhancement)

---

## Testing Strategy

### Manual Testing Checklist

**Phase 1-2: Data Structures**
- [ ] Code compiles after adding `src/levels.rs`
- [ ] Game starts with level 1 (empty obstacles)

**Phase 3: Rendering**
- [ ] Obstacles render correctly at specified positions
- [ ] Obstacle color is distinct from snake/food/borders

**Phase 4: Collision**
- [ ] Snake dies when hitting obstacle
- [ ] Food never spawns on obstacle
- [ ] Food never spawns on snake

**Phase 5: Progression**
- [ ] Score increases when eating food
- [ ] Level transitions after required food count
- [ ] New obstacles load correctly
- [ ] Snake resets to starting position
- [ ] Foods eaten counter resets

**Phase 6: Edge Cases**
- [ ] Game over still works (border collision)
- [ ] Restart resets to level 1
- [ ] Level wrapping works (after level 5 → cycles)
- [ ] Transition overlay shows/hides correctly

---

## Implementation Order

### Week 1: Foundation & Obstacles

**Day 1-2**: Phase 1 & 2
- Create `src/levels.rs`
- Define 5 level layouts
- Extend `Game` struct with new fields
- Update `Game::new()`

**Day 3-4**: Phase 3
- Add obstacle rendering
- Test visual appearance
- Adjust colors if needed

**Day 5**: Phase 4
- Implement collision detection
- Update food spawning logic
- Test all collision scenarios

### Week 2: Level System

**Day 1-2**: Phase 5.1-5.2
- Add score tracking to `check_eating()`
- Implement transition methods
- Test single level completion

**Day 3-4**: Phase 5.3-5.4
- Modify `update()` for transitions
- Update `restart()` logic
- Test full multi-level gameplay

**Day 5**: Testing & Polish
- Manual testing checklist
- Fix any edge case bugs
- Adjust timing constants if needed

### Week 3 (Optional): Text & Polish

**Day 1-3**: Phase 6
- Research text rendering options
- Implement score display
- Implement level display

**Day 4-5**: Polish
- Add transition animations
- Tweak level difficulty
- Balance food requirements

---

## Key Integration Points

### Files Modified:
1. ✅ `src/main.rs` - Add `mod levels;` (1 line)
2. ✅ `src/levels.rs` - **NEW FILE** (~100 lines)
3. ✅ `src/game.rs` - Major changes (~150 lines added/modified)
4. ✅ `src/drawing.rs` - Minor changes (~10 lines)
5. ⚪ `src/snake.rs` - **NO CHANGES NEEDED**

### External Dependencies:
- ⚪ No new dependencies required for MVP
- 🔵 Optional: Text rendering crate for Phase 6

---

## Rollback Strategy

Each phase is independent enough to rollback:

**Phase 1-2**: Remove `src/levels.rs`, revert `Game` struct
**Phase 3**: Remove obstacle rendering from `draw()`
**Phase 4**: Remove collision checks, revert `add_food()`
**Phase 5**: Remove transition logic from `update()`

---

## Success Criteria

✅ **Minimum Viable Product (MVP)**:
- 5 distinct levels with different obstacle layouts
- Obstacles render and block snake movement
- Food spawns avoid obstacles
- Score tracking (internal, no display yet)
- Level progression after eating required food
- Smooth transitions between levels
- Game restart resets to level 1

✅ **Enhanced Version** (Optional):
- Score display on screen
- Level number display
- Transition animations with text ("Level 2!")
- High score persistence

---

## Estimated Code Impact

| File | Lines Before | Lines After | Change |
|------|-------------|-------------|--------|
| src/levels.rs | 0 | ~100 | +100 |
| src/game.rs | 168 | ~300 | +132 |
| src/drawing.rs | 32 | ~45 | +13 |
| src/main.rs | 52 | 53 | +1 |
| **Total** | **252** | **~498** | **+246** |

**Actual total**: ~246 lines of new code (within predicted 200-400 range)
