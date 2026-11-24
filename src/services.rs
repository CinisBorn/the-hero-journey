use crate::{database::Database, hero::Hero};

pub struct Service {
    conn: Database,
}

impl Default for Service {
    fn default() -> Self {
        Self::new()
    }
}

impl Service {
    pub fn new() -> Self {
        Self {
            conn: Database::default()
        }
    }
    
    /// Creates a new hero with a name and goal, then 
    /// record it on database.
    pub fn create_new_hero(&self, hero: &Hero) {
        let name: &str = &hero.name;
        let goal: &str = &hero.goal;
    
        self.conn.insert_hero(name, goal);
    }
}
