#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Role {
    CEO,
    Manager,
    Worker,
}

impl From<&str> for Role {
    fn from(value: &str) -> Self {
        match value {
            "CEO" => Role::CEO,
            "Manager" => Role::Manager,
            _ => Role::Worker,
        }
    }
}

pub type Link = Option<Box<Worker>>;

#[derive(Debug, PartialEq)]
pub struct WorkEnvironment {
    pub grade: Link,
}

#[derive(Debug, PartialEq)]
pub struct Worker {
    pub role: Role,
    pub name: String,
    pub next: Link,
}

impl WorkEnvironment {
    pub fn new() -> Self {
        Self { grade: None }
    }

    pub fn add_worker(&mut self, name: &str, role: &str) {
        let next = self.grade.take();
        self.grade = Some(Box::new(Worker {
            role: Role::from(role),
            name: name.to_string(),
            next,
        }));
    }

    pub fn remove_worker(&mut self) -> Option<String> {
        self.grade.take().map(|worker| {
            self.grade = worker.next;
            worker.name
        })
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
        self.grade
            .as_ref()
            .map(|worker| (worker.name.clone(), worker.role))
    }
}
#[cfg(test)]
mod tests {
    use super::{Role, WorkEnvironment};

    #[test]
    fn example_flow() {
        let mut list = WorkEnvironment::new();

        list.add_worker("Marie", "CEO");
        list.add_worker("Monica", "Manager");
        list.add_worker("Ana", "Normal Worker");
        list.add_worker("Alice", "Normal Worker");
        assert_eq!(
            list.last_worker(),
            Some(("Alice".to_string(), Role::Worker))
        );
        list.remove_worker();
        list.remove_worker();
        list.remove_worker();
        assert_eq!(
            list,
            WorkEnvironment {
                grade: Some(Box::new(super::Worker {
                    role: Role::CEO,
                    name: "Marie".to_string(),
                    next: None,
                }))
            }
        );
        list.remove_worker();
        assert_eq!(list, WorkEnvironment { grade: None });
    }
}
