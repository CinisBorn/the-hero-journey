use inquire::{Select, Text};

use crate::{cli::Character, sounds};

#[derive(Debug)]
pub struct Task {
    pub name: String,
    pub details: String,
    pub frequency: String,
    pub difficulty: String,
    pub hero_name: String
}

impl Default for Task {
    fn default() -> Self {
        Self {
            name: String::default(),
            details: String::default(),
            frequency: String::default(),
            difficulty: String::default(),
            hero_name: String::default()
        }
    }
}

impl Task {
    pub fn new_task(heroes: Vec<Character>) -> Self {
        let mut task = Self::default();
        
        let difficulty = vec!["Easy", "Medium", "Hard"];
        let frequency  = vec!["Day", "Week", "Month"];

        let message_a = "What's the name of task?";
        let message_b = "Why do you want to complete this task?";
        let message_c = "Select the task difficulty";
        let message_d = "Select the task frequency";
        let message_e = "Who do you would like attribute this task?";
            
        if let Ok(name) = Text::new(&message_a).prompt() {
            task.name = name;
            sounds::ring();
        } else {
            eprintln!("There was an error. Try again later")
        }
        
        if let Ok(dtls) = Text::new(message_b).prompt() {
            task.details = dtls;
            sounds::ring()
        } else {
            eprintln!("There was an error. Try again later")
        }
        
        if let Ok(diff) = Select::new(message_c, difficulty).prompt() {
            task.difficulty = diff.to_string();
            sounds::ring();
        } else {
            eprintln!("There was an error. Try again later")
        }
        
        if let Ok(freq) = Select::new(message_d, frequency).prompt() {
            task.frequency = freq.to_string();
            sounds::ring()
        } else {
            eprintln!("There was an error. Try again later")
        }

        let hero_names: Vec<String> = heroes.into_iter().map(|h| h.name).collect();
        if let Ok(hero) = Select::new(message_e, hero_names).prompt() {
            task.hero_name = hero;
            sounds::ring()
        } else {
            eprintln!("There was an error. Try again later")
        }

        println!("{task:?}");
        
        task
    }
}