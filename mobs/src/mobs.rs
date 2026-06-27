pub mod boss;
pub mod member;

use crate::boss::Boss;
use crate::member::{Member, Role};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq, Clone)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn new(name: &str, boss: Boss) -> Self {
        Self {
            name: name.to_string(),
            boss,
            members: HashMap::new(),
            cities: HashSet::new(),
            wealth: 0,
        }
    }

    pub fn recruit(&mut self, info: (&str, u32)) {
        self.members
            .insert(info.0.to_string(), Member::new(info.1));
    }

    pub fn attack(&mut self, other: &mut Mob) {
        let my = self.power();
        let his = other.power();

        let (lose, win) = if my > his {
            (other, self)
        } else {
            (self, other)
        };

        let key = lose
            .members
            .iter()
            .min_by_key(|(_, m)| m.age)
            .map(|(n, _)| n.clone());

        if let Some(k) = key {
            lose.members.remove(&k);
        }

        if lose.members.is_empty() {
            win.cities.extend(lose.cities.drain());
            win.wealth += lose.wealth;
            lose.wealth = 0;
        }
    }

    pub fn steal(&mut self, other: &mut Mob, money: u64) {
        let x = money.min(other.wealth);
        other.wealth -= x;
        self.wealth += x;
    }

    pub fn conquer_city(&mut self, mobs: &[&Mob], city: String) {
        if mobs.iter().all(|m| !m.cities.contains(&city)) {
            self.cities.insert(city);
        }
    }

    fn power(&self) -> u32 {
        self.members
            .values()
            .map(|m| match m.role {
                Role::Associate => 1,
                Role::Soldier => 2,
                Role::Caporegime => 3,
                Role::Underboss => 4,
            })
            .sum()
    }
}
