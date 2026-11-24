use std::io;
use std::io::{stdout, Write};

use crossterm::terminal;

use interface::navigation;

use crate::services::Service;

mod hero;
mod sounds;
mod helpers;
mod database;
mod error;
mod services;
mod interface;

fn main() -> io::Result<()> {
    let services = Service::default();
    let options = vec!["Create new hero", "Load Save"];

    terminal::enable_raw_mode()?;
    
    loop {
        helpers::clear_terminal()?;

        write!(stdout(), "======= THE HERO JOURNEY =======\r\n\r\n")?;
        let option = navigation::select(&options)?;

        match option {
            "Create new hero" => {
                let mut hero = hero::Hero::default();
                hero.create_hero()?;
                services.create_new_hero(&hero);
            },
            _ => {
                break
            }
        }
    }
    
    terminal::disable_raw_mode()?;
    Ok(())
}