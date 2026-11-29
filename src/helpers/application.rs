//! Provides utilities function for application process handling.

use std::process;
use crossterm::terminal;

use crate::sounds;

pub fn finish_with_game_over(code: i32) -> Result<(), std::io::Error> {
    sounds::gameover();
    terminal::disable_raw_mode()?;
    process::exit(code);
}

