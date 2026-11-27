use std::process;
use std::io::{Write, stdout};

use crate::{helpers, interface};
use crate::{
    database::Database,
    hero::Hero,
    interface::navigation::select
};

pub struct Service {
    conn: Database,
}

impl Default for Service {
    fn default() -> Self {
        Self::new()
    }
}

impl Service {
    pub fn new() -> Self {
        Self {
            conn: Database::default(),
        }
    }

    /// Creates a new hero with a name and goal, then
    /// record it on database.
    pub fn create_new_hero(&self, hero: &Hero) {
        let name: &str = &hero.name;
        let goal: &str = &hero.goal;

        self.conn.insert_hero(name, goal);
    }

    /// Loads an hero save. Once the hero save is loaded, the
    /// hero information is showed on terminal.
    pub fn load_save(&self) -> Result<(), std::io::Error> {
        let heroes = self.conn.get_heroes().unwrap_or_else(|err| {
            eprintln!("Something goes wrong: {}", err.to_string());
            process::exit(1)
        });

        let hero_names = heroes
            .iter()
            .map(|hero| hero.name.as_str())
            .collect::<Vec<&str>>();

        helpers::clear_terminal()?;

        let title = "Load hero save";
        interface::styles::title_box(title.len(), title)?;
        
        let opt  = select(&hero_names, 4)?;
        let hero = heroes
            .iter()
            .find(|hero| hero.name == opt);
        

        if let Some(hero) = hero {
            self.start_journey(hero)?;
        } 

        Ok(())
    }

    /// Starts the hero journey printing the 
    /// hero information on terminal and 
    /// asking for the next action.
    pub fn start_journey(&self, hero: &Hero) -> Result<(), std::io::Error> {
        let options = vec!["Create new task", "Exit to menu"];

        loop {
            helpers::clear_terminal()?;

            let hero_info = format!("\
                Hero's name: {}\r\n\
                Hero's goal: {}\r\n\
                ", hero.name, hero.goal
            );

            let len = helpers::count_lines(&hero_info);
            write!(stdout(), "{}", hero_info)?;
            
            let option = select(&options, len as u16)?;
            
            match option {
                "Exit to menu" => break Ok(()),
                "Create new task" => {
                    use crate::tasks;
                    let task = tasks::Task::new(hero.name.to_owned());
                    self.conn.insert_task(&task);
                }
                _ => {}
            }
        }
    }
}
