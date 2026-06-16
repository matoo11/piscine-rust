extern crate json;

pub mod err;

use err::{ParseErr, ReadErr};
use std::{error::Error, fs, io};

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
        let content = fs::read_to_string(path).map_err(|e| {
            Box::new(ReadErr {
                child_err: Box::new(e),
            }) as Box<dyn Error>
        })?;

        let data = json::parse(&content).map_err(|e| {
            Box::new(ParseErr::Malformed(Box::new(e))) as Box<dyn Error>
        })?;

        let title = data["title"].as_str().ok_or_else(|| {
            Box::new(ParseErr::Malformed(Box::new(io::Error::new(
                io::ErrorKind::InvalidData,
                "missing title",
            )))) as Box<dyn Error>
        })?;

        let mut tasks = Vec::new();

        for task in data["tasks"].members() {
            tasks.push(Task {
                id: task["id"].as_u32().unwrap_or(0),
                description: task["description"].as_str().unwrap_or("").to_string(),
                level: task["level"].as_u32().unwrap_or(0),
            });
        }

        if tasks.is_empty() {
            return Err(Box::new(ParseErr::Empty));
        }

        Ok(TodoList {
            title: title.to_string(),
            tasks,
        })
    }
}