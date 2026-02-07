# Level System with Obstacles - PRD

Based on comprehensive research of the rust-snake codebase, here's the top recommendation for a **medium-to-large** feature that would significantly enhance the game:

## 🏆 Top Recommendation: **Level System with Obstacles**

### Why This Feature?

This is the perfect "medium-large" feature because it:
1. **Builds on existing architecture** naturally (collision detection, rendering, game state)
2. **Adds meaningful complexity** without requiring architectural changes
3. **Introduces new patterns** (level data structures, progression system)
4. **Requires 200-400 lines** of new code (solid medium-large scope)
5. **No new dependencies** needed

### What It Would Include:

#### Core Components:
1. **Level Data Structure**
   - Define obstacle layouts for different levels
   - Could be hard-coded arrays or loaded from files
   - Example: `Vec<Vec<(i32, i32)>>` for obstacle positions per level

2. **Obstacle Rendering & Collision**
   - New obstacle blocks drawn on board
   - Extend collision detection to check obstacles
   - Different visual style from borders

3. **Level Progression**
   - Start at Level 1
   - Advance to next level after eating N food items (e.g., 5)
   - Each level adds more/harder obstacles
   - Display current level on screen

4. **Level Transition**
   - Brief pause between levels
   - "LEVEL 2" overlay animation
   - Reset snake position, clear food

5. **Score System** (bundled)
   - Track total score across levels
   - Points per food: base_points × level_multiplier
   - Display during gameplay

### Technical Implementation:

```rust
// New structures needed:
pub struct Obstacle {
    x: i32,
    y: i32,
}

pub struct Level {
    number: u32,
    obstacles: Vec<Obstacle>,
    food_required: u32,
}

// Game struct additions:
pub struct Game {
    // ... existing fields ...
    current_level: u32,
    obstacles: Vec<Obstacle>,
    score: u32,
    foods_eaten_this_level: u32,
    level_transition_time: f64,
    is_transitioning: bool,
}
```

### Files That Would Change:

1. **`src/game.rs`** (major changes ~150 lines)
   - Add level system fields
   - Implement `load_level()` method
   - Modify collision detection for obstacles
   - Add level progression logic
   - Score tracking

2. **`src/drawing.rs`** (minor changes ~20 lines)
   - Add `draw_obstacle()` function
   - Possibly `draw_text()` for score/level display

3. **`src/main.rs`** (minimal changes ~5 lines)
   - No major changes needed

4. **New file: `src/levels.rs`** (~100 lines)
   - Define level layouts
   - Level progression rules
   - Could be data-driven later

### Why This Over Other Features?

| Feature | Size | Impact | Complexity | Architectural Fit |
|---------|------|--------|------------|-------------------|
| **Level System** | **Large** | **High** | **Medium** | **Excellent** ✅ |
| Score Only | Small | Medium | Low | Excellent |
| Speed Increase | Small | Medium | Low | Excellent |
| Multiplayer | X-Large | High | Very High | Poor (requires networking) |
| AI Snake | Large | Medium | High | Medium (new game mode) |
| Sound Effects | Medium | Medium | Medium | Good (new dependency) |

### Development Path:

**Phase 1: Obstacles (Week 1)**
- Add obstacle data structure
- Implement rendering
- Extend collision detection
- Test with single static level

**Phase 2: Level System (Week 1)**
- Design 5-10 level layouts
- Implement level progression
- Add transition states
- Level display

**Phase 3: Score System (Week 1)**
- Score tracking
- Score display
- Level multipliers
- High score (optional persistence)

### Learning Opportunities:

This feature would teach/demonstrate:
- **Data-driven design** (level definitions)
- **State machines** (transitioning between levels)
- **Text rendering** in Piston (new skill)
- **Game progression systems**
- **Balancing complexity** (level design)

### Alternative: **Multiplayer Mode** (Large)

If you want something even bigger, a local multiplayer mode would be:
- Player 1: Arrow keys
- Player 2: WASD keys
- Two snakes on same board
- First to die loses

**Size**: 300-500 lines, touches all modules, introduces new game mode logic

---

## My Recommendation: Start with **Level System**

It's the sweet spot of:
- ✅ Meaningful feature that changes gameplay significantly
- ✅ Medium-large scope (2-3 weeks)
- ✅ Fits existing architecture perfectly
- ✅ No dependency changes needed
- ✅ Good showcase of game design patterns
