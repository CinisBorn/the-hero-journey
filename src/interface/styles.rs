use std::io::{Write, stdout};
use crossterm::{
    execute, style::{Attribute::{self, Bold, Reset}, ResetColor, SetAttribute},
};

pub fn title_box(width: usize, content: &str) -> Result<(), std::io::Error> {
    let top_bottom = "=".repeat(width);
    let top_bottom = format!("  {top_bottom}");
    let content = format!("  {}", content);
    let content = format!(
        "{top_bottom}\r\n\
        {content}\r\n\
        {top_bottom}\r\n\r\n",
    );

    let mut out = stdout();
    
    execute!(out, SetAttribute(Bold))?;
    write!(out, "{content}")?;
    out.flush()?;
    execute!(out, SetAttribute(Reset))?;
    
    Ok(())
}