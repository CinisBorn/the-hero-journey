#[derive(Debug)]
pub enum OperationError {
    InternalError
}

impl std::error::Error for OperationError {}
impl std::fmt::Display for OperationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InternalError => {
                write!(f, 
                    "Something goes wrong...\n\
                    report the issue at: \
                    https://github.com/CinisBorn/hero-journey"
                )
            }
        }
    }
}

use rusqlite::ErrorCode;

use crate::sounds;
use crate::helpers;

pub trait DatabaseError {
    /// Handle constraint errors
    /// 
    /// A sound effect is played and a message
    /// describing the constraint error is
    /// printed on terminal.
    /// 
    /// The main thread sleeps for two seconds for
    /// pratical reasons as:
    /// 
    /// - The user can see the error message
    /// - The sound effect can be played until the end
    /// 
    /// Once this function returns, the user should
    /// get back to the previous screen.
    fn constraint_error(&self, message: &str) {
        let audio = sounds::AudioManager::new();
        println!("{}", message);

        audio.error();
        std::thread::sleep(std::time::Duration::from_secs(2));
    }

    /// Simultaneously prints a generic message error 
    /// on terminal and play the `gameover` sound effect.
    /// 
    /// The process is finished with status code of `1`
    /// once the above behavior is complete.
    fn generic_error(&self, err: &str) {
        eprintln!(
            "There was an error. Please try again later:\n\
            {err}\n Report the issue at: \
            https://github.com/CinisBorn/hero-journey"
        );

        helpers::application::finish_with_game_over(1)
            .expect("Failed to finish the process correctly");
    }
}

impl DatabaseError for ErrorCode {}