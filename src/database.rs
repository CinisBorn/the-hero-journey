use rusqlite::Connection;
use crate::cli::Character;

pub struct Database {
    conn: Connection,
}

impl Default for Database {
    fn default() -> Self {
        let db = Connection::open("./database/db.sqlite").unwrap();
        
        db.execute("CREATE TABLE IF NOT EXISTS characters (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            goal TEXT NOT NULL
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
}