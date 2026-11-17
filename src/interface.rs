use std::time::Duration;

use crate::{cli::Hero, sounds};

use inquire::Select;

pub struct Interface();

impl Interface {
    pub fn load_save(heroes: Vec<Hero>) {
        if heroes.is_empty() {
            println!(
                "No save available.\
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
            },
            Err(_) => eprintln!("There was an error. Please try again later...")
        }
    }
}