extern crate json;

mod err;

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

        let arr = data["tasks"].members();

        let mut tasks = Vec::new();

        for task in arr {
            let id = task["id"].as_u32().ok_or_else(|| {
                Box::new(ParseErr::Malformed(Box::new(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing id",
                )))) as Box<dyn Error>
            })?;

            let description = task["description"].as_str().ok_or_else(|| {
                Box::new(ParseErr::Malformed(Box::new(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing description",
                )))) as Box<dyn Error>
            })?;

            let level = task["level"].as_u32().ok_or_else(|| {
                Box::new(ParseErr::Malformed(Box::new(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing level",
                )))) as Box<dyn Error>
            })?;

            tasks.push(Task {
                id,
                description: description.to_string(),
                level,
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