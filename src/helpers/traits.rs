use std::fmt::Display;

/// Provides utilities for text manipulation.
pub trait TextUtilities: Display {
    /// Creates a new string with the
    /// same content, but with a `CRLF`
    /// at the end.
    /// ```no_run
    /// # /*
    /// input: "my amazing test"
    /// output: "my amazing test\r\n"
    /// # */
    /// ```
    fn with_crlf(&self) -> String {
        format!("{}\r\n", self)
    }
}

impl TextUtilities for &String {}
impl TextUtilities for String {}
impl TextUtilities for &str {}
