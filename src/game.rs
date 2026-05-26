use piston_window::types::Color;
use piston_window::*;

use drawing::{draw_block, draw_heart, draw_rectange};
use rand::{thread_rng, Rng};
use snake::{Direction, Snake};

const FOOD_COLOR: Color = [0.90, 0.49, 0.13, 1.0];
const BORDER_COLOR: Color = [0.741, 0.765, 0.78, 1.0];
const GAMEOVER_COLOR: Color = [0.91, 0.30, 0.24, 0.5];
const HEART_COLOR: Color = [0.55, 0.20, 0.80, 1.0];
const HEART_X: i32 = 10;
const HEART_Y: i32 = 10;

const MOVING_PERIOD: f64 = 0.2; // in second
const RESTART_TIME: f64 = 1.0; // in second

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
    // When the game is running, it represents the waiting time from the previous moving
    // When the game is over, it represents the waiting time from the end of the game
    waiting_time: f64,
}

impl Game {
    pub fn new(width: i32, height: i32) -> Game {
        Game {
            snake: Snake::new(2, 2),
            waiting_time: 0.0,
            food_exist: true,
            food_x: 5,
            food_y: 3,
            width: width,
            height: height,
            is_game_over: false,
        }
    }

    pub fn key_pressed(&mut self, key: Key) {
        if self.is_game_over {
            return;
        }

        let dir = match key {
            Key::Up => Some(Direction::Up),
            Key::Down => Some(Direction::Down),
            Key::Left => Some(Direction::Left),
            Key::Right => Some(Direction::Right),
            // Ignore other keys
            _ => return,
        };

        if dir.unwrap() == self.snake.head_direction().opposite() {
            return;
        }

        // Check if the snake hits the border
        self.update_snake(dir);
    }

    pub fn draw(&self, con: &Context, g: &mut G2d) {
        draw_heart(HEART_COLOR, HEART_X, HEART_Y, con, g);
        self.snake.draw(con, g);

        // Draw the food
        if self.food_exist {
            draw_block(FOOD_COLOR, self.food_x, self.food_y, con, g);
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
    }

    pub fn update(&mut self, delta_time: f64) {
        self.waiting_time += delta_time;

        // If the game is over
        if self.is_game_over {
            if self.waiting_time > RESTART_TIME {
                self.restart();
            }
            return;
        }

        // Check if the food still exists
        if !self.food_exist {
            self.try_add_food();
        }

        // Move the snake
        if self.waiting_time > MOVING_PERIOD {
            self.update_snake(None);
        }
    }

    fn check_eating(&mut self) {
        let (head_x, head_y): (i32, i32) = self.snake.head_position();
        if self.food_exist && self.food_x == head_x && self.food_y == head_y {
            self.food_exist = false;
            self.snake.restore_last_removed();
        }
    }

    fn check_if_the_snake_alive(&self, dir: Option<Direction>) -> bool {
        let (next_x, next_y) = self.snake.next_head_position(dir);

        // Check if the snake hits itself
        if self.snake.is_overlap_except_tail(next_x, next_y) {
            return false;
        }

        // Check if the snake overlaps with the border
        next_x > 0 && next_y > 0 && next_x < self.width - 1 && next_y < self.height - 1
    }

    fn is_heart_position(x: i32, y: i32) -> bool {
        x == HEART_X && y == HEART_Y
    }

    fn can_spawn_food_at(&self, x: i32, y: i32) -> bool {
        !self.snake.is_overlap_except_tail(x, y) && !Self::is_heart_position(x, y)
    }

    fn food_spawn_candidates(&self) -> Vec<(i32, i32)> {
        let mut candidates = Vec::new();

        for x in 1..(self.width - 1) {
            for y in 1..(self.height - 1) {
                if self.can_spawn_food_at(x, y) {
                    candidates.push((x, y));
                }
            }
        }

        candidates
    }

    fn try_add_food(&mut self) -> bool {
        let candidates = self.food_spawn_candidates();

        if candidates.is_empty() {
            self.food_exist = false;
            return false;
        }

        let mut rng = thread_rng();
        let index = rng.gen_range(0..candidates.len());
        let (new_x, new_y) = candidates[index];

        self.food_x = new_x;
        self.food_y = new_y;
        self.food_exist = true;
        true
    }

    fn update_snake(&mut self, dir: Option<Direction>) {
        if self.check_if_the_snake_alive(dir) {
            self.snake.move_forward(dir);
            self.check_eating();
        } else {
            self.is_game_over = true;
        }
        self.waiting_time = 0.0;
    }

    fn restart(&mut self) {
        self.snake = Snake::new(2, 2);
        self.waiting_time = 0.0;
        self.food_exist = true;
        self.food_x = 5;
        self.food_y = 3;
        self.is_game_over = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn food_cannot_spawn_on_heart() {
        let game = Game::new(20, 20);

        assert!(!game.can_spawn_food_at(HEART_X, HEART_Y));
    }

    #[test]
    fn food_can_spawn_on_clear_non_heart_position() {
        let game = Game::new(20, 20);

        assert!(game.can_spawn_food_at(5, 3));
    }

    #[test]
    fn initial_food_position_is_not_heart() {
        let game = Game::new(20, 20);

        assert!(!Game::is_heart_position(game.food_x, game.food_y));
    }

    #[test]
    fn try_add_food_returns_false_when_no_candidates_exist() {
        let mut game = Game::new(2, 2);
        game.food_exist = true;

        assert!(!game.try_add_food());
        assert!(!game.food_exist);
    }

    #[test]
    fn food_spawn_candidates_exclude_heart_and_include_open_cell() {
        let game = Game::new(20, 20);
        let candidates = game.food_spawn_candidates();

        assert!(!candidates.contains(&(HEART_X, HEART_Y)));
        assert!(candidates.contains(&(6, 3)));
    }
}
