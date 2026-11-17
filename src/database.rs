use std::process;

use rusqlite::Connection;
use crate::{cli::Character, error::OperationError, sounds, tasks::Task};

pub struct Database {
    conn: Connection,
}

impl Default for Database {
    fn default() -> Self {
        Self::new()
    }
}

impl Database {
    fn new() -> Self {
        let conn = Connection::open("./database/db.sqlite")
            .unwrap_or_else(|err| Self::handle_error(err));

        Self::initialize(&conn)
            .unwrap_or_else(|err| Self::handle_error(err));

        Self { conn }
    }

    fn initialize(conn: &Connection) -> rusqlite::Result<()> {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS heroes (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                goal TEXT NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                details TEXT NOT NULL,
                frequency TEXT NOT NULL,
                completed INTEGER DEFAULT 0,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                difficulty TEXT NOT NULL,
                hero TEXT NOT NULL,
                FOREIGN KEY (hero) REFERENCES heroes(name)
            )",
            [],
        )?;

        Ok(())
    }

    fn handle_error(err: rusqlite::Error) -> ! {
        eprintln!(
            "Database initialization failed: {err}\n\
            Report the issue at: \
            https://github.com/CinisBorn/hero-journey"
        );

        process::exit(1);
    }
}

impl Database {
    pub fn create_hero(&self, char: &Character)  {
        let res = self.conn.execute(
            "INSERT INTO heroes 
            (name, goal) VALUES (?1, ?2)", 
            (char.name.as_str(), char.goal.as_str())
        );

        if let Err(value) = res {
            let code = value
                .sqlite_error_code()
                .expect("Error code");

            match code {
                rusqlite::ErrorCode::ConstraintViolation => {
                    eprintln!("A hero with this name already exists");
                    sounds::gameover();
                    process::exit(1)
                },
                _ => {
                    eprintln!(
                        "There was an error. Please try again later:\n\
                        {value}\n Report the issue at: \
                        https://github.com/CinisBorn/hero-journey"
                    );

                    sounds::gameover();
                    process::exit(1)
                }
            }
        }
    }

    pub fn get_heroes(&self) -> Result<Vec<Character>, OperationError> {
        let mut stmt = self.conn.prepare(
            "SELECT name, goal FROM heroes"
        ).map_err(|_| {
            OperationError::InternalError
        })?;

        let rows = stmt.query_map([], |row| {
            Ok(Character {
                name: row.get(0).unwrap(),
                goal: row.get(1).unwrap()
            })
        }).map_err(|_| {
            OperationError::InternalError
        })?;

        let mut heroes = Vec::new();

        for hero in rows {
            heroes.push(hero.unwrap());
        }
        
        Ok(heroes)
    }
    
    pub fn show_char(&self, name: &str) {
        let mut stmt = self.conn.prepare(
            "SELECT name, goal FROM heroes WHERE name = ?1"
        ).unwrap();

        let res = stmt.query_map([name], |row| {
            Ok(Character {
                name: row.get(0).unwrap(),
                goal: row.get(1).unwrap()
            })
        }).unwrap();

        for character in res {
            println!("{:?}", character.unwrap())
        }
    }

    pub fn create_task(&self, task: &Task) {
        self.conn.execute(
            "INSERT INTO tasks
            (name, details, frequency, difficulty, hero)
            VALUES (?1, ?2, ?3, ?4, ?5)", 
            (
                task.name.as_str(), 
                task.details.as_str(), 
                task.frequency.as_str(),
                task.difficulty.as_str(),
                task.hero_name.as_str()
            )
        ).unwrap();
    }

    pub fn show_tasks(&self, name: &str) {
        let mut stmt = self.conn.prepare(
            "SELECT 
            name, details, frequency, difficulty, hero
            FROM tasks WHERE hero = ?1"
        ).unwrap();

        let res = stmt.query_map([name], |row| {
            Ok(Task {
                name: row.get(0).unwrap(),
                details: row.get(1).unwrap(),
                frequency: row.get(2).unwrap(),
                difficulty: row.get(3).unwrap(),
                hero_name: row.get(4).unwrap()
            })
        }).unwrap();

        for character in res {
            println!("{:?}", character.unwrap())
        }
    }
}