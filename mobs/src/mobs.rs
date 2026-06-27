pub mod boss;
pub mod member;
use boss::Boss;
use member::Member;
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
        Mob {
            name: name.to_string(),
            boss,
            members: HashMap::new(),
            cities: HashSet::new(),
            wealth: 0,
        }
    }

    pub fn recruit(&mut self, info: (&str, u32)) {
        let (n, a) = info;
        self.members.insert(n.to_string(), Member::new(a));
    }

    pub fn attack(&mut self, other: &mut Mob) {
        let p1 = self.power_combat_score();
        let p2 = other.power_combat_score();

        let (lose, win) = if p1 > p2 {
            (other, self)
        } else {
            (self, other)
        };

        if let Some((n, _)) = lose
            .members
            .iter()
            .min_by_key(|(_, m)| m.age)
            .map(|(n, m)| (n.clone(), m.clone()))
        {
            lose.members.remove(&n);
        }

        if lose.members.is_empty() {
            win.cities.extend(lose.cities.drain());
            win.wealth += lose.wealth;
            lose.wealth = 0;
        }
    }

    pub fn steal(&mut self, other: &mut Mob, amount: u64) {
        let x = amount.min(other.wealth);
        other.wealth -= x;
        self.wealth += x;
    }

    pub fn conquer_city(&mut self, mobs: &[&Mob], city: String) {
        let found = mobs.iter().any(|m| m.cities.contains(&city));

        if !found {
            self.cities.insert(city);
        }
    }

    fn power_combat_score(&self) -> u32 {
        self.members.values().map(|m| m.role as u32).sum()
    }
}
