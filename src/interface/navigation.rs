use std::io::Write;
use std::io::stdout;

use crossterm::event;
use crossterm::event::Event;

use crate::helpers::application;
use crate::helpers::{self, traits::TextUtilities};
use crate::interface::styles;

/// Prints the `options` on terminal and allow the user
/// selects some of options using the keyboard (UP or Down keys)
pub fn select<'a>(options: &'a Vec<&str>, cursor: u16) -> Result<&'a str, std::io::Error> {
    let mut selected = 0;

    loop {
        helpers::clear_terminal_line(cursor)?;
       
        for (idx, value) in options.iter().enumerate() {
            if idx == selected {

                styles::Text::new(
                    &format!("> {}", value.with_crlf()),
                    crossterm::style::Color::Cyan
                ).colorize_text()?;
            }  
            else {
                write!(stdout(), "  {}\r\n", value)?;
            }
        }

        if let Event::Key(event) = event::read()? {
            match event.code {
                event::KeyCode::Up => {
                    selected = selected.saturating_sub(1);
                },
                event::KeyCode::Down => {
                    selected = (selected + 1).min(options.len() - 1);
                },
                event::KeyCode::Enter => {
                    break Ok(options[selected])
                },
                event::KeyCode::Esc => application::finish_with_status_code(0)?,
                _ => {}
            }
        }
    }
}
