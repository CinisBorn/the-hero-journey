mod sounds;
mod cli;

fn main() {
    let mut character = cli::Character::default();

    character.create_character();
    println!("{character:?}");
}
