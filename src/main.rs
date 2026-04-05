pub mod game_board;
pub mod keyboard_input;

use keyboard_input::begin_tracking_input;

fn main() -> std::io::Result<()> {
    let result = begin_tracking_input();
    result
}
