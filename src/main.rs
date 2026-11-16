use inquire::Select;

mod sounds;
mod cli;
mod database;
mod tasks;

fn main() {
    let options = vec!["Create new hero", "Create new task"];
    let option  = Select::new("What would you like to do?", options).prompt();
    let db = database::Database::default();
    
    if let Ok(choice) = option {
        match choice {
            "Create new hero" => {
                let mut hero = cli::Character::default();
                hero.create_character();

                db.add_char(&hero);
                db.show_char(&hero.name);
            },
            "Create new task" => {
                let task = tasks::Task::new_task();
                db.create_task(&task);
                db.show_tasks(&task.hero_name);
            }
            _ => {}
        }
    } else {
        eprint!("There was an error. Please try again")
    }
}
