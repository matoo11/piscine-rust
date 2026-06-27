#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GameSession {
    pub id: u32,
    pub player1: (String, u32),
    pub player2: (String, u32),
    pub max_games: u32,
}

impl GameSession {
    pub fn new(id: u32, p1_name: String, p2_name: String, max_games: u32) -> GameSession {
        GameSession {
            id,
            player1: (p1_name, 0),
            player2: (p2_name, 0),
            max_games,
        }
    }

    fn needed_to_win(&self) -> u32 {
        self.max_games / 2 + 1
    }

    fn game_over(&self) -> bool {
        let win_score = self.needed_to_win();
        self.player1.1 == win_score || self.player2.1 == win_score
    }

    pub fn update_score(&mut self, name: &str) {
        if self.game_over() {
            return;
        }

        if self.player1.0 == name {
            self.player1.1 += 1;
        } else if self.player2.0 == name {
            self.player2.1 += 1;
        }
    }

    pub fn read_winner(&self) -> Option<&(String, u32)> {
        if !self.game_over() {
            return None;
        }

        if self.player1.1 > self.player2.1 {
            Some(&self.player1)
        } else if self.player2.1 > self.player1.1 {
            Some(&self.player2)
        } else {
            None
        }
    }

    pub fn delete(self) -> String {
        format!("game deleted: id -> {}", self.id)
    }
}