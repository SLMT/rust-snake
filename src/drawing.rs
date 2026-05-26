
use piston_window::Context;
use piston_window::G2d;
use piston_window::rectangle;
use piston_window::types::Color;

const BLOCK_SIZE: f64 = 25.0;
const HEART_PATTERN: [[bool; 5]; 5] = [
    [false, true, false, true, false],
    [true, true, true, true, true],
    [true, true, true, true, true],
    [false, true, true, true, false],
    [false, false, true, false, false],
];

pub fn to_gui_coord(game_coord: i32) -> f64 {
    (game_coord as f64) * BLOCK_SIZE
}

pub fn to_gui_coord_u32(game_coord: i32) -> u32 {
    to_gui_coord(game_coord) as u32
}

pub fn draw_block(color: Color, x: i32, y: i32, con: &Context, g: &mut G2d) {
    let gui_x = to_gui_coord(x);
    let gui_y = to_gui_coord(y);

    rectangle(color, [gui_x, gui_y,
            BLOCK_SIZE, BLOCK_SIZE], con.transform, g);
}

pub fn draw_heart(color: Color, x: i32, y: i32, con: &Context, g: &mut G2d) {
    let gui_x = to_gui_coord(x);
    let gui_y = to_gui_coord(y);
    let mini_block_size = BLOCK_SIZE / HEART_PATTERN.len() as f64;

    for (row, pattern_row) in HEART_PATTERN.iter().enumerate() {
        for (col, filled) in pattern_row.iter().enumerate() {
            if *filled {
                rectangle(
                    color,
                    [
                        gui_x + (col as f64) * mini_block_size,
                        gui_y + (row as f64) * mini_block_size,
                        mini_block_size,
                        mini_block_size,
                    ],
                    con.transform,
                    g,
                );
            }
        }
    }
}

pub fn draw_rectange(color: Color, start_x: i32, start_y: i32, width: i32, height: i32, con: &Context, g: &mut G2d) {
    let gui_start_x = to_gui_coord(start_x);
    let gui_start_y = to_gui_coord(start_y);

    rectangle(color, [gui_start_x, gui_start_y,
            BLOCK_SIZE * (width as f64), BLOCK_SIZE * (height as f64)], con.transform, g);
}
