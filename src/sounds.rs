use rodio::Decoder;
use std::{fs::File, time::Duration};

pub fn ring() {
    let handle = rodio::DeviceSinkBuilder::open_default_sink().expect("works");
    rodio::Player::connect_new(&handle.mixer());
    
    let song = File::open("./sounds/ring.mp3").unwrap();
    let decoder = Decoder::try_from(song).unwrap();

    handle.mixer().add(decoder);

    std::thread::sleep(Duration::from_secs(2));
}
