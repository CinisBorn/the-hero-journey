use std::io::{Write, stdout};

use crossterm::execute;
use crossterm::style::{Attribute::{Bold, Reset}};
use crossterm::style::{
    Color,
    ResetColor, 
    SetAttribute, 
    SetForegroundColor
};

pub struct Title {
    title: String
}

impl Title {
    /// Creates a new instance of Title.
    /// 
    /// A title is usually present on the menu and selection
    /// screens. 
    pub fn new(title: &str) -> Self {
        Self { title: title.to_owned() }
    }

    /// Prints the title between a sequency of "=".
    /// 
    /// ```no_run
    /// # use crate::interface::styles::navigation::Title;
    /// # fn main() {
    /// Title::new("My Title").banner_style().unwrap();
    /// # }
    /// ```
    /// Prints:
    /// ```no_run
    /// /*
    ///     ========
    ///     My Title
    ///     ========
    /// */
    /// ```
    /// 
    /// The title is formatted in `bold`. It cannot be changed
    /// in the present moment.
    pub fn banner_style(&self) -> Result<(), std::io::Error> {
        let top_bottom = "=".repeat(self.title.len());
        let top_bottom = format!("  {top_bottom}");
        let content = format!("  {}", self.title);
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
}

pub struct Text {
    content: String,
    color: Color
}

impl Text {
    pub fn new(content: &str, color: Color) -> Self {
        Self {
            content: content.to_owned(),
            color
        }
    }
    
    pub fn colorize_text(&self) -> Result<(), std::io::Error> {
        let mut out = stdout();
    
        execute!(out, SetForegroundColor(self.color))?;
        write!(out, "{}", self.content)?;
        execute!(out, ResetColor)?;
        
        Ok(())
    }
}