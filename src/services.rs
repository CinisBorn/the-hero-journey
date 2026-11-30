use std::process;
use std::io::{Write, stdout};

use crossterm::terminal;

use crate::helpers::traits::TextUtilities;
use crate::interface::styles::{Text, Title};
use crate::interface::navigation::select;
use crate::helpers::{self, print_content};
use crate::database::Database;
use crate::hero::Hero;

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
        let heroes = self.conn.get_heroes();

        let hero_names = heroes
            .iter()
            .map(|hero| hero.name.as_str())
            .collect::<Vec<&str>>();

        helpers::clear_terminal()?;

        Title::new("Load hero save").banner_style()?;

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
        let options = vec![
            "Create new task", "Select task",
            "Exit to menu",
        ];

        loop {
            helpers::clear_terminal()?;

            Title::new("HERO INFORMATION").banner_style()?;

            let hero_info = format!("\
                  {:>1} Hero's name: {}\r\n\
                  {:>1} Hero's goal: {}\r\n\r\n\
                ", "", hero.name, "", hero.goal
            );

            helpers::print_content(&hero_info)?;
            self.show_number_of_tasks(&hero.name)?;
            
            let number_of_lines = helpers::count_lines(&hero_info);
            let cursor_position = (number_of_lines + 5) as u16;
            
            let option = select(&options, cursor_position)?;
            
            match option {
                "Exit to menu" => break Ok(()),
                "Create new task" => {
                    use crate::tasks;
                    let task = tasks::Task::new(hero.name.to_owned());
                    self.conn.insert_task(&task);
                },
                "Select task" => self.show_tasks(&hero.name)?,
                _ => {}
            }
        }
    }
    
    pub fn show_tasks(&self, hero: &str) -> Result<(), std::io::Error> {
        helpers::clear_terminal()?;

        let tasks = self
            .conn
            .get_tasks(hero);
        let tasks_names: Vec<&str> = tasks
            .iter()
            .map(|task| task.name.as_str())
            .collect();

        if tasks_names.is_empty() {
            return Ok(())
        } else {
            let opt  = select(&tasks_names, 0)?;
            let task = tasks
                .iter()
                .find(|task| task.name == opt)
                .unwrap_or_else(|| {
                    eprintln!("Task not found");
                    terminal::disable_raw_mode().unwrap();
                    process::exit(1)
                });

            helpers::clear_terminal()?;
            print_content(&format!("\
                {:>1} Task name: {}\r\n\
                {:>1} Task details:\r\n\r\n   {}\r\n\r\n\
                {:>1} Task created at: {}\r\n\
                {:>1} Times completed: {}\r\n\
                {:>1} Task Dificulty: {}\r\n",
                "", task.name, "", task.details, 
                "", task.created_at, "", task.completed,
                "", task.dificulty
            ))?;

            self.handle_task(&task.name)?;
        }
        
        Ok(())
    }

    fn show_number_of_tasks(&self, hero_name: &str) -> Result<(), std::io::Error> {
        use crossterm::style::Color::Magenta;
        
        let number_of_tasks = self.conn.hero_tasks_number(hero_name);
        let message = format!("  |- Total tasks: {} -|", number_of_tasks);

        Text::new(&message.with_crlf(), Magenta).colorize_text()?;
        
        Ok(())
    }

    fn handle_task(&self, task_name: &str) -> Result<(), std::io::Error> {
        let opts = vec!["Completed", "Delete", "Exit"];
        let opt = select(&opts, 10)?;

        match opt {
            "Delete" => self.conn.delete_task(task_name),
            "Completed" => self.conn.task_completed(task_name),
            _ => {}
        }
        
        Ok(())
    }
}
