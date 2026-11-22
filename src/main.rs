use std::io::{self, Write, stdout};
use crossterm::{cursor, event::{self, KeyCode}, execute, terminal};

mod cli;

fn main() -> io::Result<()> {
    let options = vec!["Create new hero", "Load Save"];
    let mut selected = 0;

    terminal::enable_raw_mode()?;
    
    loop {
        execute!(
            std::io::stdout(), 
            terminal::Clear(terminal::ClearType::All),
            cursor::MoveTo(0,0)
        )?;
        
        write!(stdout(),"====== HABIT QUEST ======\r\n\r\n")?;
        for (i, o) in options.iter().enumerate() {
            if i == selected {
                write!(std::io::stdout()," > {}\r\n", o)?; 
            } else {
                write!(std::io::stdout(),"   {}\r\n", o)?;
            }
        }
        
        if let event::Event::Key(k) = event::read()? {
            match k.code {
                KeyCode::Up => {
                    selected = selected.saturating_sub(1);
                },
                KeyCode::Down => {
                    selected = (selected + 1).min(options.len() - 1);
                },
                KeyCode::Enter => {
                    match selected {
                        0 => {
                            let mut hero = cli::Hero::default();
                            hero.create_hero()?;
                            println!("Hero name: {}", hero.name);
                        },
                        _ => break
                    }
                },
                KeyCode::Esc => break,
                _ => { }
            }
        }
    }
    
    terminal::disable_raw_mode()?;
    Ok(())
}