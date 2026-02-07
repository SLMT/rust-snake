# Testing Strategy: Level System Implementation

## Overview

Since the codebase has **no automated tests**, this document provides a comprehensive manual testing strategy for validating the level system implementation.

---

## Current Testing Context

### Existing Test Infrastructure
- ❌ No test framework (`[dev-dependencies]` empty)
- ❌ No `#[cfg(test)]` modules
- ❌ No `tests/` directory
- ❌ No CI/CD pipeline

### Testing Approach
- ✅ Manual gameplay testing
- ✅ Compilation verification
- ✅ Visual inspection
- ✅ Edge case validation

---

## Phase-by-Phase Testing

## Phase 1: Foundation - Data Structures

### Test: Module Compilation

**After Creating `src/levels.rs`**:

```bash
cargo build
```

**Expected Output**:
```
   Compiling rust-snake v0.1.0
    Finished dev [unoptimized + debuginfo] target(s) in X.XXs
```

**Failure Signs**:
- Module not found errors
- Import errors
- Type mismatch errors

### Test: Level Data Validity

**Manual Verification**:

1. Open `src/levels.rs`
2. For each level, verify:
   - ✅ All obstacle coordinates are within bounds (1-18 for 20x20 grid)
   - ✅ No obstacle at (2,2) - snake starting position
   - ✅ No obstacle at (5,3) - initial food position
   - ✅ `food_required` is reasonable (5-10 range)

**Example Check for Level 2**:
```rust
// Level 2 obstacles at x=10, y=5-8
// Board is 20x20, valid range is 1-18
// Snake starts at (2,2) - CLEAR ✅
// Food spawns at (5,3) - CLEAR ✅
```

### Test: get_level() Function

**Add Temporary Test in main()**:

```rust
fn main() {
    // Temporary test
    let level1 = levels::get_level(1);
    println!("Level 1: {} obstacles, {} food required",
             level1.obstacles.len(), level1.food_required);

    let level5 = levels::get_level(5);
    println!("Level 5: {} obstacles, {} food required",
             level5.obstacles.len(), level5.food_required);

    // ... rest of main
}
```

**Run**:
```bash
cargo run
```

**Expected Console Output**:
```
Level 1: 0 obstacles, 5 food required
Level 5: 12 obstacles, 8 food required
```

**Remove test code after verification**

---

## Phase 2: Rendering

### Test: Obstacle Rendering

**Procedure**:
1. Compile and run game
2. Start at Level 1 (should be empty)
3. Use debugger or temporary code to force Level 2:

```rust
// Temporary: In Game::new(), change:
current_level: 2,  // Force level 2
obstacles: get_level(2).obstacles,
```

4. Run game and verify:
   - ✅ Obstacles appear as gray blocks
   - ✅ Obstacles are in correct positions
   - ✅ Snake can move around obstacles
   - ✅ Visual clarity (obstacles distinguishable from borders)

**Visual Checklist**:
- [ ] Obstacle color is distinct (gray)
- [ ] Obstacles don't flicker
- [ ] Obstacles render on top of background
- [ ] Obstacles render below borders

### Test: Transition Overlay

**Temporary Force Transition**:

```rust
// In Game::new():
is_transitioning: true,
```

**Visual Check**:
- [ ] Semi-transparent blue overlay appears
- [ ] Snake and food still visible beneath
- [ ] Game is paused (snake doesn't move)

**Revert temporary changes after test**

---

## Phase 3: Collision Detection

### Test: Obstacle Collision

**Setup**: Load Level 2 (vertical wall at x=10, y=5-8)

**Test Cases**:

1. **Approach from Left**
   - Move snake right toward obstacle
   - **Expected**: Game over when hitting obstacle
   - **Actual**: _____

2. **Approach from Right**
   - Position snake on right side (manually edit start position)
   - Move left toward obstacle
   - **Expected**: Game over
   - **Actual**: _____

3. **Approach from Top**
   - Move snake down toward obstacle
   - **Expected**: Game over
   - **Actual**: _____

4. **Approach from Bottom**
   - Move snake up toward obstacle
   - **Expected**: Game over
   - **Actual**: _____

5. **Parallel Movement**
   - Move snake alongside obstacle (not toward it)
   - **Expected**: Snake moves normally
   - **Actual**: _____

### Test: Food Spawning with Obstacles

**Procedure**:
1. Start Level 2
2. Eat food 20 times (observe spawn positions)
3. Track where food spawns

**Verification**:
- [ ] Food never spawns on obstacles
- [ ] Food never spawns on snake
- [ ] Food never spawns on borders
- [ ] Food spawns are reasonably distributed

**Edge Case**: Level 5 (many obstacles)
- [ ] Food still spawns successfully
- [ ] No infinite loop (food finds valid position)

---

## Phase 4: Level Progression

### Test: Score Tracking

**Add Temporary Debug Output**:

```rust
fn check_eating(&mut self) {
    // ... existing code ...
    self.score += POINTS_PER_FOOD * self.current_level;
    println!("Score: {}", self.score);  // TEMP
    // ... rest
}
```

**Test Sequence**:
1. Start game (Level 1)
2. Eat 1 food
3. **Expected Console**: `Score: 10` (10 × 1)
4. Eat 2nd food
5. **Expected Console**: `Score: 20`

**After Level Transition to Level 2**:
6. Eat 1 food
7. **Expected Console**: `Score: 40` (20 + 10×2)

**Remove debug output after verification**

### Test: Level Transition Trigger

**Level 1 Test** (5 food required):

| Food Eaten | Expected Behavior |
|-----------|-------------------|
| 1 | Game continues |
| 2 | Game continues |
| 3 | Game continues |
| 4 | Game continues |
| 5 | **Transition starts** |

**Verify**:
- [ ] Transition triggers at exact food count
- [ ] Transition doesn't trigger early
- [ ] Counter resets after transition

### Test: Transition Duration

**Procedure**:
1. Trigger transition (eat 5 food in Level 1)
2. Start timer (use phone/watch)
3. Wait for transition to complete

**Expected**:
- Transition lasts ~2 seconds (`LEVEL_TRANSITION_TIME`)
- Snake resets to (2,2)
- New obstacles appear
- Foods eaten counter reset

**Verify**:
- [ ] Transition duration feels appropriate
- [ ] No input accepted during transition
- [ ] Snake doesn't move during transition

### Test: Level Loading

**Level Sequence Test**:

1. Complete Level 1 (eat 5 food)
   - [ ] Transitions to Level 2
   - [ ] Correct obstacles appear (vertical wall)

2. Complete Level 2 (eat 5 food)
   - [ ] Transitions to Level 3
   - [ ] Correct obstacles appear (L-shape)

3. Complete Level 3 (eat 6 food)
   - [ ] Transitions to Level 4
   - [ ] Correct obstacles appear (cross)

4. Complete Level 4 (eat 7 food)
   - [ ] Transitions to Level 5
   - [ ] Correct obstacles appear (4 corners)

5. Complete Level 5 (eat 8 food)
   - [ ] Wraps back to Level 1 (or continues pattern)

---

## Phase 5: Integration Testing

### Test: Game Over Behavior

**Scenario 1: Hit Obstacle**
- [ ] Game over overlay appears
- [ ] Game over color is red semi-transparent
- [ ] Wait 1 second
- [ ] Game restarts at Level 1
- [ ] Score resets to 0

**Scenario 2: Hit Border**
- [ ] Same behavior as hitting obstacle
- [ ] Confirms existing game over logic still works

**Scenario 3: Hit Self**
- [ ] Grow snake to length 5+
- [ ] Turn into self
- [ ] Confirm game over triggers

### Test: Restart Behavior

**After Game Over**:
- [ ] Snake resets to (2,2) with 3 blocks
- [ ] Food appears at (5,3)
- [ ] Level resets to 1
- [ ] Score resets to 0
- [ ] Obstacles clear (Level 1 has none)
- [ ] Foods eaten counter = 0

### Test: Input During Transition

**Procedure**:
1. Trigger level transition
2. While overlay is showing, press arrow keys rapidly

**Expected**:
- [ ] No direction changes
- [ ] Snake doesn't move
- [ ] Input queued or ignored
- [ ] Game remains stable

---

## Edge Case Testing

### Edge Case 1: Rapid Food Eating

**Setup**: Use debugger to position food next to snake

**Test**:
- Eat 5 food very quickly (< 1 second total)
- **Expected**: Transition still triggers correctly
- **Verify**: No race conditions or double-transitions

### Edge Case 2: Level Progression While Dying

**Setup**: Position snake to die on same move as eating final food

**Test**:
- Move toward food + obstacle simultaneously
- **Expected**: Either game over OR level complete (consistent behavior)
- **Verify**: No crash, no stuck state

### Edge Case 3: Many Obstacles

**Setup**: Create test level with 100+ obstacles

```rust
6 => Level::new(6, vec![
    // Fill most of board with obstacles
    // ... many obstacle definitions ...
], 10),
```

**Test**:
- Game still playable
- Food spawning doesn't hang
- Performance acceptable

### Edge Case 4: No Valid Food Positions

**Setup**: Create impossible level (theoretical)

```rust
// Board: 20x20 = 400 tiles
// Border: ~76 tiles
// Obstacles: fill remaining space
// Snake: ~3-10 tiles
// Result: No room for food
```

**Expected**:
- `add_food()` loops indefinitely (BUG)
- **Mitigation**: Ensure levels always have space

**Level Design Rule**: Max obstacles < (board_area - border - max_snake_length - 1)

---

## Performance Testing

### Test: Frame Rate

**Procedure**:
1. Run game on target hardware
2. Observe visual smoothness

**Levels to Test**:
- Level 1 (0 obstacles): Baseline
- Level 5 (12 obstacles): Moderate
- Stress test (100 obstacles): Maximum

**Expected**:
- 60 FPS maintained (or VSync rate)
- No stuttering during transitions
- Obstacle rendering doesn't slow game

### Test: Memory Usage

**Procedure** (macOS):
```bash
cargo build --release
./target/release/rust-snake &
top -pid $(pgrep rust-snake)
```

**Monitor**:
- Memory usage stable (< 50 MB)
- No memory leaks over 10 minutes
- Level transitions don't spike memory

---

## Regression Testing

### Ensure Existing Features Still Work

**Pre-Implementation Checklist**:
- [ ] Snake moves in all 4 directions
- [ ] Arrow keys respond correctly
- [ ] Cannot reverse 180° instantly
- [ ] Food spawns randomly
- [ ] Eating food grows snake
- [ ] Border collision kills snake
- [ ] Self-collision kills snake
- [ ] Game restarts after 1 second
- [ ] ESC key exits game
- [ ] Window title is "Rust Snake"

**Post-Implementation Checklist**:
- [ ] All above features still work
- [ ] No regressions introduced
- [ ] Game still playable without obstacles

---

## User Acceptance Testing

### Playability Test

**Participants**: 2-3 people unfamiliar with code

**Tasks**:
1. Play for 5 minutes
2. Try to complete Level 1
3. Experience level transition
4. Encounter obstacles in Level 2+

**Questions**:
- Is level progression clear?
- Are obstacles visually distinct?
- Is transition duration appropriate?
- Is difficulty curve reasonable?

**Feedback Categories**:
- 🟢 Works as expected
- 🟡 Works but confusing
- 🔴 Broken or unclear

---

## Debug Tools & Helpers

### Temporary Debug Overlays

**Add to `Game::draw()` for testing**:

```rust
// Debug: Show level number (requires text rendering)
// Temporary: Print to console instead
println!("Level: {}, Score: {}, Foods: {}/{}",
         self.current_level,
         self.score,
         self.foods_eaten_this_level,
         get_level(self.current_level).food_required);
```

### Quick Level Skip (Testing Only)

**Add to `key_pressed()` temporarily**:

```rust
// TEMP: Press S to skip level
if key == Key::S {
    self.start_level_transition();
}
```

**Remove before release!**

### Obstacle Visualization (Testing Only)

**Add different colors per level**:

```rust
const OBSTACLE_COLOR_L1: Color = [0.5, 0.5, 0.5, 1.0];
const OBSTACLE_COLOR_L2: Color = [0.6, 0.4, 0.4, 1.0];
const OBSTACLE_COLOR_L3: Color = [0.4, 0.6, 0.4, 1.0];
// ... use based on current_level
```

Helps visually confirm level loading.

---

## Test Execution Log Template

```markdown
## Test Run: [Date]

### Environment
- OS: macOS / Linux / Windows
- Rust Version: 1.XX.X
- Cargo Version: 1.XX.X
- Hardware: [CPU, RAM]

### Phase 1: Foundation
- [ ] Compilation: PASS/FAIL
- [ ] Level data valid: PASS/FAIL
- [ ] get_level() works: PASS/FAIL

### Phase 2: Rendering
- [ ] Obstacles visible: PASS/FAIL
- [ ] Transition overlay: PASS/FAIL
- [ ] Visual clarity: PASS/FAIL

### Phase 3: Collision
- [ ] Obstacle collision: PASS/FAIL
- [ ] Food avoids obstacles: PASS/FAIL

### Phase 4: Progression
- [ ] Score tracking: PASS/FAIL
- [ ] Level transition: PASS/FAIL
- [ ] Level loading: PASS/FAIL

### Phase 5: Integration
- [ ] Game over: PASS/FAIL
- [ ] Restart: PASS/FAIL
- [ ] Input during transition: PASS/FAIL

### Edge Cases
- [ ] Rapid eating: PASS/FAIL
- [ ] Many obstacles: PASS/FAIL

### Regressions
- [ ] All existing features: PASS/FAIL

### Notes
- [Any bugs found]
- [Performance observations]
- [UX feedback]
```

---

## Bug Report Template

```markdown
**Bug**: [Short description]

**Severity**: Critical / High / Medium / Low

**Steps to Reproduce**:
1. Start game
2. [Action]
3. [Action]
4. [Observed behavior]

**Expected**: [What should happen]

**Actual**: [What actually happens]

**Environment**:
- OS: [macOS/Linux/Windows]
- Rust: [version]
- Commit: [git hash]

**Logs/Screenshots**: [If any]

**Possible Cause**: [Theory]
```

---

## Success Criteria

### MVP Ready When:
- ✅ All Phase 1-5 tests pass
- ✅ No critical bugs
- ✅ No regressions
- ✅ Playable for 10+ minutes without crash
- ✅ Levels 1-5 completable
- ✅ Smooth transitions

### Enhanced Version Ready When:
- ✅ All MVP criteria met
- ✅ Text rendering works (score/level display)
- ✅ Positive user feedback
- ✅ Performance acceptable (60 FPS)
- ✅ Edge cases handled gracefully

---

## Future: Automated Testing

**When Ready to Add Tests**:

```toml
# Cargo.toml
[dev-dependencies]
# For unit tests (already available)
# For integration tests
# criterion = "0.5"  # For benchmarks
```

**Test Structure**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_obstacle_collision() {
        let obstacle = Obstacle { x: 5, y: 5 };
        // ... test collision logic
    }

    #[test]
    fn test_level_progression() {
        let mut game = Game::new(20, 20);
        // ... simulate eating food
        // assert!(game.current_level == 2);
    }
}
```

---

## Summary

**Total Manual Test Cases**: ~50+
**Estimated Testing Time**: 3-4 hours per full run
**Recommended Frequency**: After each phase completion
**Critical Tests**: Collision detection, level progression, restart behavior
