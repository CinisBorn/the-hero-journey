use std::{io, thread, time::Duration};
use crate::sounds;

#[derive(Debug)]
pub struct Character {
    pub name: String, 
    pub goal: String, 
}

impl Default for Character {
    fn default() -> Self {
        Self {
            goal: String::default(),
            name: String::default()
        }
    }
}

impl Character {    
    /// Creates the user character. 
    /// 
    /// It locks the stdin while the user is typing the
    /// character name and goal.
    pub fn create_character(&mut self) {
        let name = Self::char_name();
        let goal = Self::char_goal();

        self.name = name;
        self.goal = goal;
    }

    fn char_name() -> String {
        let mut buf = String::new();
        
        println!("Type your character name");
        let res = io::stdin().read_line(&mut buf);

        if let Err(err) = res {
            eprintln!("{}", err.to_string())
        }

        buf.pop().unwrap(); // pops break line
        sounds::ring();
        
        buf
    }

    fn char_goal() -> String {
        let mut buf = String::new();

        println!("Type your character goal");
        let res = io::stdin().read_line(&mut buf);

        if let Err(err) = res {
            eprintln!("{}", err.to_string())
        }

        buf.pop().unwrap(); // pops break line
        sounds::ring();
        thread::sleep(Duration::from_secs(1));
  
        buf
    }
}