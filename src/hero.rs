use std::process;
use std::io::stdout;
use std::io::Write;


use crossterm::event::{self, Event};
use crossterm;

use crate::helpers;
use crate::sounds;

#[derive(Debug)]
pub struct Hero {
    pub name: String,
    pub goal: String
}

impl Default for Hero {
    fn default() -> Self {
        Self {
            name: String::default(),
            goal: String::default()
        }
    }
}

impl Hero {    
    /// Creates the user character. 
    /// 
    /// It locks the stdin while the user is typing the
    /// character name and goal.
    pub fn create_hero(&mut self) -> Result<(), std::io::Error> {
        let name = Self::set_hero_name()?;
        let goal  = Self::set_goal()?;
        
        self.name = name;
        self.goal = goal;
        
        Ok(())
    }

    fn set_hero_name() -> Result<String, std::io::Error> {
        helpers::get_user_input("Enter your name")
    }

    /// Sets the hero goal.
    pub fn set_goal() -> Result<String, std::io::Error> {
        helpers::get_user_input("Enter your goal")
    }
}