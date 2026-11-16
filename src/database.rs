use rusqlite::Connection;
use crate::{cli::Character, tasks::Task};

pub struct Database {
    conn: Connection,
}

impl Default for Database {
    fn default() -> Self {
        let db = Connection::open("./database/db.sqlite").unwrap();
        
        db.execute("CREATE TABLE IF NOT EXISTS characters (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            goal TEXT NOT NULL
        )", ()).unwrap();

        db.execute("CREATE TABLE IF NOT EXISTS tasks (
          id INTEGER PRIMARY KEY, 
          name TEXT NOT NULL,
          details TEXT NOT NULL,
          frequency TEXT NOT NULL,
          completed INTEGER DEFAULT 0,
          created_at TEXT DEFAULT CURRENT_TIMESTAMP,
          difficulty TEXT NOT NULL,
          hero TEXT NOT NULL,
          FOREIGN KEY (hero) REFERENCES characters(name)
        )", ()).unwrap();
        
        Self {
            conn: db
        }
    }
}

impl Database {
    pub fn add_char(&self, char: &Character) {
        self.conn.execute(
            "INSERT INTO characters 
            (name, goal) VALUES (?1, ?2)", 
            (char.name.as_str(), char.goal.as_str())
        ).unwrap();
    }

    pub fn show_char(&self, name: &str) {
        let mut stmt = self.conn.prepare(
            "SELECT name, goal FROM characters WHERE name = ?1"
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