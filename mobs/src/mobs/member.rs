#[derive(Debug, PartialEq, Clone, Copy, Eq, PartialOrd, Ord)]
pub enum Role {
    Underboss = 4,
    Caporegime = 3,
    Soldier = 2,
    Associate = 1,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Member {
    pub role: Role,
    pub age: u32,
}

impl Member {
    pub fn new(age: u32) -> Self {
        Member {
            role: Role::Associate,
            age,
        }
    }

    pub fn get_promotion(&mut self) {
        self.role = match self.role {
            Role::Associate => Role::Soldier,
            Role::Soldier => Role::Caporegime,
            Role::Caporegime => Role::Underboss,
            Role::Underboss => panic!("Cannot promote Underboss"),
        };
    }
}
