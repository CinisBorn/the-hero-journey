//! Provides utilities function for application process handling.

use std::process;
use std::fmt;

use crossterm::terminal;

use crate::sounds;

const FAILED_PROCESS_MESSAGE: &str = "Failed to finish the process correctly";

pub fn finish_with_game_over(code: i32) -> Result<!, std::io::Error> {
    sounds::gameover();
    terminal::disable_raw_mode()?;
    process::exit(code)
}

/// Finish the process with a provided status `code`.
pub fn finish_with_status_code(code: i32) -> Result<!, std::io::Error> {
    terminal::disable_raw_mode()?;
    process::exit(code)
}

/// Finishes the process with a status code of `1` (error).
/// 
/// If it's not possible to finish the process with safety,
/// this function panics and prints a message error on
/// console describeing the error.
pub fn finish_process_with_error(err: impl fmt::Display) -> ! {
    let res = finish_with_status_code(1);
    let msg = format!("{FAILED_PROCESS_MESSAGE}: {}", err.to_string());
    res.expect(&msg);
}