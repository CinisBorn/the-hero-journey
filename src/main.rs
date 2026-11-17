use inquire::Select;
use interface::Interface;

mod sounds;
mod cli;
mod database;
mod tasks;
mod error;
mod interface;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = vec![
        "Create new hero", "Create new task",
        "Load save"
    ];
    
    let option  = Select::new("What would you like to do?", options).prompt();
    let db = database::Database::default();
    
    if let Ok(choice) = option {
        match choice {
            "Create new hero" => {
                let mut hero = cli::Hero::default();
                hero.create_character();

                db.create_hero(&hero);
                db.show_char(&hero.name);
            },
            "Create new task" => {
                let task = tasks::Task::new_task(db.get_heroes()?);
                db.create_task(&task);
                db.show_tasks(&task.hero_name);
            },
            "Load save" => {
                let heroes = db.get_heroes().unwrap();
                Interface::load_save(heroes);
            }
            _ => {}
        }
    } else {
        eprint!("There was an error. Please try again")
    }

    Ok(())
}
