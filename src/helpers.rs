use crossterm::{execute, terminal, cursor};
use crossterm::style::Color;

use crate::helpers::traits::TextUtilities;
use crate::interface::styles;

pub mod traits;
pub mod application;

/// Clear the terminal and move the cursor to top-left.
pub fn clear_terminal() -> Result<(), std::io::Error> {
    execute!(
        std::io::stdout(), 
        terminal::Clear(terminal::ClearType::All),
        cursor::MoveTo(0,0)
    )?;

    Ok(())
}

pub fn clear_terminal_line(cursor: u16) -> Result<(), std::io::Error> {
    execute!(
        std::io::stdout(), 
        terminal::Clear(terminal::ClearType::CurrentLine),
        cursor::MoveTo(0, cursor)
    )?;

    Ok(())
}

/// Finish the process with a status code of `0` (no error).
pub fn finish_with_status_code(code: i32) -> Result<(), std::io::Error> {
    terminal::disable_raw_mode()?;
    process::exit(code)
}

/// Counts the content lines.
/// 
/// It's important for preventing terminal cleaning mistakes
/// once we know the lines that it shouldn't clear.
pub fn count_lines(content: &str) -> usize {
    content.matches("\n").count() + 1
}

/// Prints the content on terminal.
/// 
/// It remove the boilerplate of:
/// ```no_run
/// let mut out = stdout();
/// 
/// write!(out, "{content}")?;
/// out.flush()?;
/// ```
pub fn print_content(content: &str) -> Result<(), std::io::Error> {
    let mut out = stdout();
    
    write!(out, "{content}")?;
    out.flush()?;

    Ok(())
}

use crate::sounds;
use crate::helpers;

use std::io::{stdout, Write};
use std::process;

use crossterm::event::{self, Event};

/// Gets the user input.
pub fn get_user_input(message: &str) -> Result<String, std::io::Error> {
    let mut buf = String::new();
    let effects = sounds::AudioManager::new();

    loop {
        helpers::clear_terminal()?;

        print_content(message)?;
        
        styles::Text::new(&buf.with_crlf(), Color::Yellow).colorize_text()?;
  
        stdout().flush()?;
        
        if let Event::Key(event) = event::read()? {
            match event.code {
                event::KeyCode::Char(char) => {
                    buf.push(char);
                    effects.keypress();
                },
                event::KeyCode::Backspace => { 
                    buf.pop();
                    effects.keypress();
                },
                event::KeyCode::Enter => break Ok(buf),
                event::KeyCode::Esc => finish_with_status_code(0)?,
                _ => {}
            }
        }
    }
}