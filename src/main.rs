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
mod tasks;

fn main() -> io::Result<()> {
    let services = Service::default();
    let options = vec!["Create new hero", "Load save"];

    terminal::enable_raw_mode()?;
    
    loop {
        helpers::clear_terminal()?;
        write!(stdout(), "======= THE HERO JOURNEY =======\r\n\r\n")?;
        let option = navigation::select(&options, 2)?;

        match option {
            "Create new hero" => {
                let hero = hero::Hero::default();
                services.create_new_hero(&hero);
            },
            "Load save" => {
                services.load_save()?;
            },
            _ => {
                break
            }
        }
    }
    
    terminal::disable_raw_mode()?;
    Ok(())
}