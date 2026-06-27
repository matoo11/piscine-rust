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

    pub fn recruit(&mut self, member_info: (&str, u32)) {
        let (name, age) = member_info;
        self.members.insert(name.to_string(), Member::new(age));
    }

    pub fn attack(&mut self, other: &mut Mob) {
        let self_power = self.power_combat_score();
        let other_power = other.power_combat_score();

        let (loser, winner) = if self_power > other_power {
            (other, self)
        } else {
            // In case of draw, attacker loses
            (self, other)
        };

        // Remove youngest member from loser
        if let Some((name, _)) = loser
            .members
            .iter()
            .min_by_key(|(_, member)| member.age)
            .map(|(n, m)| (n.clone(), m.clone()))
        {
            loser.members.remove(&name);
        }

        // If loser has zero members, transfer cities and wealth
        if loser.members.is_empty() {
            winner.cities.extend(loser.cities.drain());
            winner.wealth += loser.wealth;
            loser.wealth = 0;
        }
    }

    pub fn steal(&mut self, target: &mut Mob, amount: u64) {
        let steal_amount = amount.min(target.wealth);
        target.wealth -= steal_amount;
        self.wealth += steal_amount;
    }

    pub fn conquer_city(&mut self, mobs: &[&Mob], city: String) {
        let city_exists = mobs.iter().any(|mob| mob.cities.contains(&city));
        if !city_exists {
            self.cities.insert(city);
        }
    }

    fn power_combat_score(&self) -> u32 {
        self.members
            .values()
            .map(|member| member.role as u32)
            .sum()
    }
}
