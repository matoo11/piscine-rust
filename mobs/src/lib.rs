#[path = "mobs.rs"]
mod mobs_mod;

pub mod boss {
	pub use crate::mobs_mod::boss::*;
}

pub mod member {
	pub use crate::mobs_mod::member::*;
}

pub use mobs_mod::boss::Boss;
pub use mobs_mod::member::{Member, Role};
pub use mobs_mod::Mob;
