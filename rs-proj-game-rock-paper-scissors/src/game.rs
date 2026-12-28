use rand::seq::IndexedRandom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Rock,
    Paper,
    Scissors,
}

impl Choice {
    pub fn random() -> Self {
        *[Self::Rock, Self::Paper, Self::Scissors]
            .choose(&mut rand::rng())
            .unwrap()
    }

    pub fn against(self, opponent: Self) -> Outcome {
        use Choice::*;

        match (self, opponent) {
            (Rock, Rock) | (Paper, Paper) | (Scissors, Scissors) => Outcome::Tie,
            (Rock, Scissors) | (Paper, Rock) | (Scissors, Paper) => Outcome::Win,
            (Rock, Paper) | (Paper, Scissors) | (Scissors, Rock) => Outcome::Lose,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Win,
    Lose,
    Tie,
}

pub struct Round {
    pub player: Choice,
    pub computer: Choice,
}

impl Round {
    pub fn outcome(&self) -> Outcome {
        self.player.against(self.computer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_choice_pairs() {
        use Choice::*;
        use Outcome::*;

        let cases = [
            (Rock, Rock, Tie),
            (Rock, Paper, Lose),
            (Rock, Scissors, Win),
            (Paper, Rock, Win),
            (Paper, Paper, Tie),
            (Paper, Scissors, Lose),
            (Scissors, Rock, Lose),
            (Scissors, Paper, Win),
            (Scissors, Scissors, Tie),
        ];

        for (player, computer, expected) in cases {
            assert_eq!(
                player.against(computer),
                expected,
                "{player:?} against {computer:?}"
            );
        }
    }
}
