use crossterm::{execute, terminal, cursor};

/// Clear the terminal and move the cursor to top-left.
pub fn clear_terminal() -> Result<(), std::io::Error> {
    execute!(
        std::io::stdout(), 
        terminal::Clear(terminal::ClearType::All),
        cursor::MoveTo(0,0)
    )?;

    Ok(())
}