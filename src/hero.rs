use std::process;

use crate::helpers;

#[derive(Debug)]
pub struct Hero {
    pub name: String,
    pub goal: String
}

impl Default for Hero {
    fn default() -> Self {
        Self::new()
    }
}

impl Hero {
    pub fn new() -> Self {
        let name = Self::set_hero_name().unwrap_or_else(|err| {
            eprintln!("Something goes wrong: {}", err.to_string());
            process::exit(1)
        });
        let goal = Self::set_goal().unwrap_or_else(|err| {
            eprintln!("Something goes wrong: {}", err.to_string());
            process::exit(1)
        });
        
        Self {
            name,
            goal
        }
    }
    
    fn set_hero_name() -> Result<String, std::io::Error> {
        helpers::get_user_input("Enter your name")
    }

    /// Sets the hero goal.
    pub fn set_goal() -> Result<String, std::io::Error> {
        helpers::get_user_input("Enter your goal")
    }
}