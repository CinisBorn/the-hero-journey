use std::process;

use crate::{helpers::get_user_input, interface::navigation::select};

pub struct Task {
    pub name: String,
    pub details: String, 
    pub dificulty: String,
    pub created_at: String,
    pub owner: String,
    pub completed: u32
}

impl Task {
    /// Creates a new task.
    /// 
    /// If any adjacent I/O error occur, the error is printed on
    /// terminal and the process exits with an error code `1`.
    pub fn new(owner: String) -> Self {
        let name = get_user_input("Enter the task name: ").unwrap_or_else(|err| {
            eprintln!("Something goes wrong: {}", err.to_string());
            process::exit(1)
        });
        let details = get_user_input("Enter the task details: ").unwrap_or_else(|err| {
            eprintln!("Something goes wrong: {}", err.to_string());
            process::exit(1)
        });

        let options = vec!["Easy", "Medium", "Hard"];
        let dificulty = select(&options, 2).unwrap_or_else(|err| {
            eprintln!("Something goes wrong: {}", err.to_string());
            process::exit(1)
        });

        Self {
            name,
            details,
            dificulty: dificulty.to_owned(),
            owner,
            created_at: String::default(),
            completed: u32::default()
        }
    }
}