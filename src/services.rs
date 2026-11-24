use crate::{database::Database, hero::Hero};

/// Creates a new hero.
pub fn create_new_hero(conn: &Database, hero: &Hero) {
    let name: &str = &hero.name;
    let goal: &str = &hero.goal;

    conn.insert_hero(name, goal);
}