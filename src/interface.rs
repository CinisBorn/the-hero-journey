use std::process;
use std::time::Duration;

use crate::database::Database;
use crate::tasks;
use crate::{cli::Hero, sounds};

use inquire::Select;

pub struct Interface();

impl Interface {
    pub fn load_save(heroes: Vec<Hero>, db: &Database) {
        if heroes.is_empty() {
            println!(
                "No save available. \
                Please, create a new hero!"
            )
        }
        
        let hero_names: Vec<&str> = heroes
            .iter()
            .map(|h| h.name.as_str())
            .collect();
        
        sounds::ring();
        match Select::new("Select an hero", hero_names).prompt() {
            Ok(hero_name) => {
                sounds::ring();
                std::thread::sleep(Duration::from_secs(1));
                
                let hero: Vec<&Hero> = heroes
                    .iter()
                    .filter(|hero| hero.name == hero_name)
                    .collect();
        
                println!(
                    "Hero name: {}\n\
                    Hero goal: {}", 
                    hero[0].name, hero[0].goal
                );

                let opt = Self::hero_menu();
                Self::run(opt, hero[0], db);
            },
            Err(_) => eprintln!("There was an error. Please try again later...")
        }
    }

    pub fn create_task(hero: &Hero, db: &Database) {
        let task = tasks::Task::new_task(hero);
        db.create_task(&task);
        db.show_tasks(&task.hero_name);
    }
}

// private methods
impl Interface {
    fn hero_menu<'a>() -> &'a str {
        let options = vec!["Create new task"];
        let option  = Select::new("Select an option", options);

        if let Ok(opt) = option.prompt() {
            sounds::ring();
            return opt
        } else {
            eprintln!(
                "There was an error while \
                selecting an option"
            );
            process::exit(1)
        }
    }

    fn run(opt: &str, hero: &Hero, db: &Database) {
        match opt {
            "Create new task" => {
                Self::create_task(hero, db);
            },
            _ => {}
        }
    }
}