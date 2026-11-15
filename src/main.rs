mod sounds;
mod cli;

fn main() {
    sounds::ring();

    let mut character = cli::Character::default();

    character.create_character();
    println!("{character:?}");
}
