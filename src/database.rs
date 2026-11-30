use rusqlite::{Connection, ErrorCode};

use crate::hero::Hero;
use crate::error::DatabaseError;
use crate::tasks::Task;
use crate::helpers::application;
use crate::helpers::application::finish_process_with_error;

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
        let conn = Connection::open("./database/db.sqlite").unwrap_or_else(|err| {
            eprintln!("Failed to open the database: {err}");
            application::finish_process_with_error(err)
        });

        Self::initialize(&conn).unwrap_or_else(|err| {
            eprintln!("Failed to initialize the database: {}", err.to_string());
            application::finish_process_with_error(err)
        });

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
}

impl Database {
    pub fn insert_hero(&self, name: &str, goal: &str)  {
        let res = self.conn.execute(
            "INSERT INTO heroes 
            (name, goal) VALUES (?1, ?2)", 
            (name, goal)
        );

        if let Err(err) = res {
            let err_code = err
                .sqlite_error_code()
                .expect("Error code");

            match err_code {
                rusqlite::ErrorCode::ConstraintViolation => {
                    err.constraint_error("A hero with this name already exists");
                },
                _ => {
                    err.generic_error(&err.to_string());
                }
            }
        }
    }

    #[allow(dead_code)]
    pub fn get_heroes(&self) -> Vec<Hero> {
        let mut stmt = self
            .conn
            .prepare("SELECT name, goal FROM heroes")
            .unwrap_or_else(|err| {
                eprintln!("Internal error: {}", err);
                application::finish_process_with_error(err);
            });

        let rows = stmt.query_map([], |row| {
            let name = row.get(0).unwrap_or_else(|err| {
                eprintln!("Failed to get the hero name: {}", err);
                application::finish_process_with_error(err);
            });
            let goal = row.get(1).unwrap_or_else(|err| {
                eprintln!("Failed to get the hero goal: {}", err);
                application::finish_process_with_error(err);
            });
            
            Ok(Hero {
                name,
                goal
            })
        });
        
        let rows = rows.unwrap_or_else(|err| {
            eprintln!("Internal error: {}", err);
            application::finish_process_with_error(err);
        });

        let mut heroes = Vec::new();

        for hero in rows {
            heroes.push(hero.unwrap());
        }
        
        heroes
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
                err.constraint_error("A task with this name already exists");
            } else {
                err.generic_error(&err.to_string());
            }
        }
    }
    
    pub fn get_tasks(&self, hero: &str) -> Vec<Task> {
        let mut stmt = self.conn.prepare(
            "SELECT 
            name, details, completed, 
            created_at, difficulty, hero
            FROM tasks WHERE hero = ?1"
        ).unwrap_or_else(|err| finish_process_with_error(err));
        
        let res = stmt.query_map([hero], |row| {
            let name       = row.get(0).unwrap_or_else(|err| finish_process_with_error(err));
            let details    = row.get(1).unwrap_or_else(|err| finish_process_with_error(err));
            let completed  = row.get(2).unwrap_or_else(|err| finish_process_with_error(err));
            let created_at = row.get(3).unwrap_or_else(|err| finish_process_with_error(err));
            let dificulty  = row.get(4).unwrap_or_else(|err| finish_process_with_error(err));
            let owner      = row.get(5).unwrap_or_else(|err| finish_process_with_error(err));
            
            Ok(Task {
                name,
                details,
                completed,
                created_at,
                dificulty,
                owner
            })
        }).unwrap_or_else(|err| finish_process_with_error(err));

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
        ).unwrap_or_else(|err| finish_process_with_error(err));

        res
    }

    pub fn delete_task(&self, task_name: &str) {
        self.conn.execute(
            "DELETE FROM tasks WHERE name = ?1", 
            [task_name]
        ).unwrap_or_else(|err| finish_process_with_error(err));
    }

    pub fn task_completed(&self, task_name: &str) {
        self.conn.execute(
            "UPDATE tasks SET completed = completed + 1
            WHERE name = ?1", 
            [task_name]
        ).unwrap_or_else(|err| finish_process_with_error(err));
    }
}