# Integration Points for Level System

## Overview
This document maps exactly where and how the level system integrates with existing code, based on current codebase patterns.

---

## 1. Module System Integration

### Current Module Structure (src/main.rs:4-6)
```rust
mod snake;
mod game;
mod drawing;
```

### Required Addition
```rust
mod snake;
mod game;
mod drawing;
mod levels;  // ADD THIS LINE
```

**Why**: Rust requires explicit module declaration. The new `levels` module must be registered in `main.rs`.

---

## 2. Import Dependencies

### In `src/game.rs`

**Current Imports (lines 1-6)**:
```rust
use piston_window::types::Color;
use piston_window::*;

use drawing::{draw_block, draw_rectange};
use rand::{thread_rng, Rng};
use snake::{Direction, Snake};
```

**Add After Line 6**:
```rust
use levels::{get_level, Obstacle};
```

**Why**: `Game` needs access to level data structures and the `get_level()` function.

---

## 3. Data Structure Extensions

### Game Struct (src/game.rs:15-32)

**Current State Pattern**:
- Fields grouped by concern (food, game space, game state)
- Simple scalar types (bool, i32, f64)
- No collections except embedded in `Snake`

**Integration Strategy**: Add new section for level system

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

    // ===== ADD NEW SECTION =====
    // Level system
    current_level: u32,
    obstacles: Vec<Obstacle>,
    score: u32,
    foods_eaten_this_level: u32,
    is_transitioning: bool,
    transition_time: f64,
    // ===========================
}
```

**Pattern Match**: Follows existing organizational pattern (comments separate concerns)

---

## 4. Constructor Initialization

### Game::new() (src/game.rs:35-46)

**Current Pattern**: Direct field initialization, no complex logic

**Integration Point**:
```rust
pub fn new(width: i32, height: i32) -> Game {
    let level = get_level(1);  // ADD: Load level 1 data

    Game {
        snake: Snake::new(2, 2),
        waiting_time: 0.0,
        food_exist: true,
        food_x: 5,
        food_y: 3,
        width: width,
        height: height,
        is_game_over: false,

        // ADD: Initialize level fields
        current_level: 1,
        obstacles: level.obstacles,
        score: 0,
        foods_eaten_this_level: 0,
        is_transitioning: false,
        transition_time: 0.0,
    }
}
```

**Pattern Match**: Simple initialization, no complex builder pattern

---

## 5. Rendering Pipeline

### Current Draw Flow (src/game.rs:70-88)

**Render Order**:
1. Snake
2. Food (if exists)
3. Borders (4 rectangles)
4. Game over overlay (if game over)

**Integration Point - Add Between Food and Borders**:

```rust
pub fn draw(&self, con: &Context, g: &mut G2d) {
    self.snake.draw(con, g);

    // Draw the food
    if self.food_exist {
        draw_block(FOOD_COLOR, self.food_x, self.food_y, con, g);
    }

    // ===== ADD: Draw obstacles =====
    for obstacle in &self.obstacles {
        draw_block(OBSTACLE_COLOR, obstacle.x, obstacle.y, con, g);
    }
    // ================================

    // Draw the border
    draw_rectange(BORDER_COLOR, 0, 0, self.width, 1, con, g);
    // ... rest of borders ...

    // Draw a game-over rectangle
    if self.is_game_over {
        draw_rectange(GAMEOVER_COLOR, 0, 0, self.width, self.height, con, g);
    }

    // ===== ADD: Draw transition overlay =====
    if self.is_transitioning {
        draw_rectange([0.2, 0.5, 0.8, 0.5], 0, 0, self.width, self.height, con, g);
    }
    // =========================================
}
```

**Why This Order**:
- Obstacles render behind borders (visual hierarchy)
- Transition overlay renders last (on top of everything except game over)

---

## 6. Update Loop Integration

### Current Update Pattern (src/game.rs:90-110)

**State Checks in Order**:
1. If game over → wait for restart
2. If no food → spawn food
3. If enough time passed → move snake

**Integration Point - Add Transition Check After Game Over**:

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

    // ===== ADD: Handle level transition =====
    if self.is_transitioning {
        self.transition_time += delta_time;
        if self.transition_time > LEVEL_TRANSITION_TIME {
            self.load_next_level();
        }
        return; // Don't update game during transition
    }
    // =========================================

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

**Pattern Match**: Early return pattern for special states (game over, transitioning)

---

## 7. Collision Detection Integration

### Current Pattern (src/game.rs:120-130)

**Collision Checks**:
1. Snake self-collision → `is_overlap_except_tail()`
2. Border collision → boundary check

**Integration Point - Add Between Self and Border Check**:

```rust
fn check_if_the_snake_alive(&self, dir: Option<Direction>) -> bool {
    let (next_x, next_y) = self.snake.next_head_position(dir);

    // Check if the snake hits itself
    if self.snake.is_overlap_except_tail(next_x, next_y) {
        return false;
    }

    // ===== ADD: Check obstacle collision =====
    if self.check_obstacle_collision(next_x, next_y) {
        return false;
    }
    // ==========================================

    // Check if the snake overlaps with the border
    next_x > 0 && next_y > 0 && next_x < self.width - 1 && next_y < self.height - 1
}
```

**New Helper Method** (add after line 130):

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

**Pattern Match**:
- Helper method follows existing pattern (private, simple bool return)
- Similar to `snake.is_overlap_except_tail()` usage

---

## 8. Food Spawning Integration

### Current Pattern (src/game.rs:132-147)

**Spawn Logic**:
1. Generate random position
2. Loop until position doesn't overlap snake
3. Set food position and mark as existing

**Integration Point - Extend While Condition**:

```rust
fn add_food(&mut self) {
    let mut rng = thread_rng();

    let mut new_x = rng.gen_range(1..(self.width - 1));
    let mut new_y = rng.gen_range(1..(self.height - 1));

    // ===== MODIFY: Add obstacle check =====
    while self.snake.is_overlap_except_tail(new_x, new_y)
       || self.check_obstacle_collision(new_x, new_y) {  // ADD THIS LINE
        new_x = rng.gen_range(1..(self.width - 1));
        new_y = rng.gen_range(1..(self.height - 1));
    }
    // =======================================

    self.food_x = new_x;
    self.food_y = new_y;
    self.food_exist = true;
}
```

**Pattern Match**: Boolean OR extension of existing while condition

---

## 9. Score and Progression Integration

### Current Pattern (src/game.rs:112-118)

**Eating Logic**:
1. Check position match
2. Remove food
3. Restore snake tail (growth)

**Integration Point - Add Score Tracking**:

```rust
fn check_eating(&mut self) {
    let (head_x, head_y): (i32, i32) = self.snake.head_position();
    if self.food_exist && self.food_x == head_x && self.food_y == head_y {
        self.food_exist = false;
        self.snake.restore_last_removed();

        // ===== ADD: Score and level progression =====
        self.score += POINTS_PER_FOOD * self.current_level;
        self.foods_eaten_this_level += 1;

        let level = get_level(self.current_level);
        if self.foods_eaten_this_level >= level.food_required {
            self.start_level_transition();
        }
        // =============================================
    }
}
```

**New Methods** (add after line 157):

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

    self.snake = Snake::new(2, 2);
    self.food_exist = false;
}
```

**Pattern Match**: Private helper methods, simple state updates

---

## 10. Restart Integration

### Current Pattern (src/game.rs:159-166)

**Reset Logic**: Set all fields back to initial state

**Integration Point - Add Level System Resets**:

```rust
fn restart(&mut self) {
    self.snake = Snake::new(2, 2);
    self.waiting_time = 0.0;
    self.food_exist = true;
    self.food_x = 5;
    self.food_y = 3;
    self.is_game_over = false;

    // ===== ADD: Reset level system =====
    self.current_level = 1;
    let level = get_level(1);
    self.obstacles = level.obstacles;
    self.score = 0;
    self.foods_eaten_this_level = 0;
    self.is_transitioning = false;
    self.transition_time = 0.0;
    // ====================================
}
```

**Pattern Match**: Direct field assignment, mirrors `new()` initialization

---

## 11. Constants Integration

### Current Pattern (src/game.rs:8-13)

**Existing Constants**:
- Colors (RGBA float arrays)
- Timing (f64 seconds)
- All uppercase with type annotation

**Integration Point - Add After Line 13**:

```rust
const FOOD_COLOR: Color = [0.90, 0.49, 0.13, 1.0];
const BORDER_COLOR: Color = [0.741, 0.765, 0.78, 1.0];
const GAMEOVER_COLOR: Color = [0.91, 0.30, 0.24, 0.5];

const MOVING_PERIOD: f64 = 0.2;
const RESTART_TIME: f64 = 1.0;

// ===== ADD: Level system constants =====
const OBSTACLE_COLOR: Color = [0.5, 0.5, 0.5, 1.0];
const LEVEL_TRANSITION_TIME: f64 = 2.0;
const POINTS_PER_FOOD: u32 = 10;
// ========================================
```

**Pattern Match**: Same naming convention, grouped by type

---

## 12. No Changes Required

### Files That Don't Need Modification:

**src/snake.rs**:
- No awareness of obstacles needed
- Collision detection handled in `Game`
- Movement logic unchanged

**src/main.rs** (except mod declaration):
- Event loop unchanged
- Window setup unchanged
- No new event handlers needed

**src/drawing.rs** (minimal changes):
- Only add `Obstacle` import if creating `draw_obstacles()` helper
- Otherwise, reuse existing `draw_block()` in game.rs

---

## Summary of Touch Points

| File | Lines Modified | Lines Added | Risk Level |
|------|---------------|-------------|------------|
| src/main.rs | 1 | 1 | Low |
| src/levels.rs | 0 | ~100 | Low (new file) |
| src/game.rs | ~8 locations | ~130 | Medium |
| src/drawing.rs | 0-2 | 0-10 | Low |
| src/snake.rs | 0 | 0 | None |

**Total Integration Points**: 10 specific code locations
**Architectural Impact**: Low (all additions fit existing patterns)
**Breaking Changes**: None (all existing functionality preserved)
