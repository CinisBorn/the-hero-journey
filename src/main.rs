mod sounds;
mod cli;
mod database;


fn main() {
    let mut character = cli::Character::default();
    character.create_character();
    
    let db = database::Database::default();
    db.add_char(character);
    db.show_char("CinisBorn");
}
