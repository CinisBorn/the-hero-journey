use rodio::Decoder;
use std::fs::File;

use rodio::{DeviceSinkBuilder, Player, MixerDeviceSink};

pub struct AudioManager {
    _stream: MixerDeviceSink,
    player: Player,
}

impl AudioManager {
    pub fn new() -> Self {
        let mut stream = DeviceSinkBuilder::open_default_sink().unwrap();

        stream.log_on_drop(false);

        let player = Player::connect_new(&stream.mixer());

        Self {
            _stream: stream,
            player,
        }
    }
    
    pub fn keypress(&self) {
        self.player.stop();
        let effect = File::open("./sounds/keypress.wav").unwrap();
        let decode = Decoder::try_from(effect).unwrap();
    
        self.player.append(decode);
    }

    pub fn error(&self) {
        self.player.stop();
        let effect = File::open("./sounds/error.flac").unwrap();
        let source = Decoder::try_from(effect).unwrap();

        self.player.append(source);
    }
}


#[allow(dead_code)]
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

#[allow(dead_code)]
pub fn gameover() {
    let mut handle = rodio::DeviceSinkBuilder::open_default_sink().expect("works");
    let player = rodio::Player::connect_new(&handle.mixer());
    
    let song = File::open("./sounds/gameover.wav").unwrap();
    let decoder = Decoder::try_from(song).unwrap();

    handle.log_on_drop(false);
    
    player.append(decoder);
    player.sleep_until_end();
}
