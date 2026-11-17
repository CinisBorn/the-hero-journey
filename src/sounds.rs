use rodio::Decoder;
use std::fs::File;

pub fn ring() {
    std::thread::spawn(|| {
        let mut handle = rodio::DeviceSinkBuilder::open_default_sink().expect("works");
        let player = rodio::Player::connect_new(&handle.mixer());
        
        let song = File::open("./sounds/ring.mp3").unwrap();
        let decoder = Decoder::try_from(song).unwrap();

        handle.log_on_drop(false);
        
        player.append(decoder);
        player.sleep_until_end();
    });
}

pub fn gameover() {
    let mut handle = rodio::DeviceSinkBuilder::open_default_sink().expect("works");
    let player = rodio::Player::connect_new(&handle.mixer());
    
    let song = File::open("./sounds/gameover.wav").unwrap();
    let decoder = Decoder::try_from(song).unwrap();

    handle.log_on_drop(false);
    
    player.append(decoder);
    player.sleep_until_end();
}
