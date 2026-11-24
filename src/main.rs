use std::io;
use crossterm::terminal;

use interface::navigation;

mod hero;
mod sounds;
mod helpers;
mod database;
mod error;
mod services;
mod interface;

fn main() -> io::Result<()> {
    let database = database::Database::default();
    let options = vec!["Create new hero", "Load Save"];

    terminal::enable_raw_mode()?;
    
    loop {
        helpers::clear_terminal()?;

        let option = navigation::select(&options)?;

        match option {
            "Create new hero" => {
                let mut hero = hero::Hero::default();
                hero.create_hero()?;
                services::create_new_hero(&database, &hero);
            },
            _ => {
                break
            }
        }
    }
    
    terminal::disable_raw_mode()?;
    Ok(())
}