use inquire::Select;

mod sounds;
mod cli;
mod database;


fn main() {
    let options = vec!["Create new hero"];
    let option  = Select::new("What would you like to do?", options).prompt();

    if let Ok(choice) = option {
        match choice {
            "Create new hero" => {
                let mut hero = cli::Character::default();
                hero.create_character();

                let db = database::Database::default();
                
                db.add_char(&hero);
                db.show_char(&hero.name);
            },
            _ => {}
        }
    } else {
        eprint!("There was an error. Please try again")
    }
}
