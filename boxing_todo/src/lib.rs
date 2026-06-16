pub mod err;

pub use err::{ParseErr, ReadErr};
pub use json::{parse, stringify};
pub use std::error::Error;

use std::{fs::File, io::Read};

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        let mut file = File::open(path).map_err(|e| {
            Box::new(ReadErr {
                child_err: Box::new(e),
            }) as Box<dyn Error>
        })?;

        let mut s = String::new();

        file.read_to_string(&mut s).map_err(|e| {
            Box::new(ReadErr {
                child_err: Box::new(e),
            }) as Box<dyn Error>
        })?;

        let parsed =
            parse(&s).map_err(|e| Box::new(ParseErr::Malformed(Box::new(e))) as Box<dyn Error>)?;

        let title = parsed["title"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let mut tasks = Vec::new();

        for task in parsed["tasks"].members() {
            tasks.push(Task {
                id: task["id"].as_u32().unwrap_or(0),
                description: task["description"]
                    .as_str()
                    .unwrap_or("")
                    .to_string(),
                level: task["level"].as_u32().unwrap_or(0),
            });
        }

        if tasks.is_empty() {
            return Err(Box::new(ParseErr::Empty));
        }

        Ok(TodoList { title, tasks })
    }
}