use std::io::{Write, stdout};

use crossterm::execute;
use crossterm::style::{Attribute::{Bold, Reset}};
use crossterm::style::{
    Color,
    ResetColor, 
    SetAttribute, 
    SetForegroundColor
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

pub fn colorize_text(color: Color, content: &str) -> Result<(), std::io::Error> {
    let mut out = stdout();

    execute!(out, SetForegroundColor(color))?;
    write!(out, "{content}")?;
    execute!(out, ResetColor)?;
    
    Ok(())
}