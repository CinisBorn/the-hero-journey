use std::process;

use rusqlite::{Connection, ErrorCode};

use crate::hero::Hero;
use crate::error::OperationError;
use crate::{helpers, sounds};
use crate::tasks::Task;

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
                name TEXT NOT NULL UNIQUE,
                details TEXT NOT NULL,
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
    pub fn insert_hero(&self, name: &str, goal: &str)  {
        let res = self.conn.execute(
            "INSERT INTO heroes 
            (name, goal) VALUES (?1, ?2)", 
            (name, goal)
        );

        if let Err(value) = res {
            let code = value
                .sqlite_error_code()
                .expect("Error code");

            match code {
                rusqlite::ErrorCode::ConstraintViolation => {
                    let audio = sounds::AudioManager::new();
                    println!("A hero with this name already exists");

                    audio.error();
                    std::thread::sleep(std::time::Duration::from_secs(2));
                },
                _ => {
                    eprintln!(
                        "There was an error. Please try again later:\n\
                        {value}\n Report the issue at: \
                        https://github.com/CinisBorn/hero-journey"
                    );

                    helpers::application::finish_with_game_over(1)
                        .expect("Failed to finish the process correctly");
                }
            }
        }
    }

    #[allow(dead_code)]
    pub fn get_heroes(&self) -> Result<Vec<Hero>, OperationError> {
        let mut stmt = self.conn.prepare(
            "SELECT name, goal FROM heroes"
        ).map_err(|_| {
            OperationError::InternalError
        })?;

        let rows = stmt.query_map([], |row| {
            Ok(Hero {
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
}

// Tasks related implementation
impl Database {
    pub fn insert_task(&self, task: &Task) {
        let res = self.conn.execute(
            "INSERT INTO tasks 
            (name, details, difficulty, hero)
            VALUES (?1, ?2, ?3, ?4)", 
            [
                task.name.to_owned(), 
                task.details.to_owned(), 
                task.dificulty.to_owned(), 
                task.owner.to_owned()
            ]
        );

        if let Err(err) = res {
            let err_code = err
                .sqlite_error_code()
                .expect("Failed to get the error code");

            if let ErrorCode::ConstraintViolation = err_code {
                let audio = sounds::AudioManager::new();
                println!("A task with this name already exists");

                audio.error();
                std::thread::sleep(std::time::Duration::from_secs(2));
            } else {
                eprintln!(
                    "There was an error. Please try again later:\n\
                    {err}\n Report the issue at: \
                    https://github.com/CinisBorn/hero-journey"
                );

                helpers::application::finish_with_game_over(1)
                    .expect("Failed to finish the process correctly");
            }
        }
    }
    pub fn get_tasks(&self, hero: &str) -> Vec<Task> {
        let mut stmt = self.conn.prepare(
            "SELECT 
            name, details, completed, 
            created_at, difficulty, hero
            FROM tasks WHERE hero = ?1"
        ).unwrap();

        let res = stmt.query_map([hero], |row| {
            Ok(Task {
                name: row.get(0).unwrap(),
                details: row.get(1).unwrap(),
                completed: row.get(2).unwrap(),
                created_at: row.get(3).unwrap(),
                dificulty: row.get(4).unwrap(),
                owner: row.get_unwrap(5)
            })
        }).unwrap();

        let mut tasks = Vec::new();

        for task in res {
            tasks.push(task.unwrap());
        }

        tasks
    }
    
    pub fn hero_tasks_number(&self, hero_name: &str) -> i64 {
        let res: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE hero = ?1", 
            [hero_name], 
            |row| row.get(0)
        ).unwrap();

        res
    }

    pub fn delete_task(&self, task_name: &str) {
        self.conn.execute(
            "DELETE FROM tasks WHERE name = ?1", 
            [task_name]
        ).unwrap();
    }

    pub fn task_completed(&self, task_name: &str) {
        self.conn.execute(
            "UPDATE tasks SET completed = completed + 1
            WHERE name = ?1", 
            [task_name]
        ).unwrap();
    }
}