use std::io;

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
    let options = vec![
        "Create new hero", "Load save",
        "Exit"
    ];

    terminal::enable_raw_mode()?;
    
    loop {
        helpers::clear_terminal()?;
        
        let title = "THE HERO JOURNEY";
        interface::styles::title_box(title.len(), title)?;
        
        let option = navigation::select(&options, 4)?;

        match option {
            "Create new hero" => {
                let hero = hero::Hero::default();
                services.create_new_hero(&hero);
            },
            "Load save" => {
                services.load_save()?;
            },
            "Exit" => break,
            _ => {}
        }
    }
    
    terminal::disable_raw_mode()?;
    Ok(())
}