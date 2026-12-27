//! One seed for each game, and from it one seed for each thing that is left to chance.
//!
//! Two games never look alike, and the same seed always gives the same game again.

/// What is left to chance. No two behaviours share a number, or one could give the other away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum Behaviour {
    /// How the bikes and the clothes of the other riders look.
    RiderLooks = 0,
    /// Which animals live beside the streets, and where.
    HomesOfStrays = 5,
    /// What those animals do.
    Strays = 6,
    /// Which animals come to which puddle.
    Puddles = 15,
    /// What the animals at the puddles do.
    Drinkers = 16,
    /// When a dog barks somewhere in the night.
    Barks = 24,
    /// Where the police check, who does it and what they find.
    Police = 27,
    /// Who flees, and where a client wants to go.
    Rides = 28,
    /// Who among the strangers is a bandit.
    Strangers = 33,
    /// How high or low each sound is.
    Sounds = 37,
    /// When a thief comes to a parked bike, by day and at night.
    Thefts = 58,
    /// Which parts a crash breaks.
    Parts = 69,
    /// The pieces that a broken part falls into.
    Pieces = 70,
    /// Dust, smoke and splashes.
    Puffs = 72,
    /// How the other riders ride.
    Riders = 88,
    /// Whether another rider helps.
    Colleagues = 89,
    /// Who waits for a moto-taxi, and where.
    Clients = 90,
    /// Which parties cross the main street, and where.
    PlacesOfCrossings = 118,
    /// When and how those parties cross.
    Crossings = 119,
    /// Where a second client wants to go.
    SecondClients = 198,
    /// Who brings luggage or a pig along.
    Luggage = 225,
    /// Where the cars drive.
    Cars = 237,
    /// Who shops at which stall of a market.
    Shoppers = 370,
    /// When and where lightning comes.
    Lightning = 292,
    /// Who comes out to see a crash, and for how long.
    Onlookers = 305,
    /// Which animals have a temper, and where they live.
    HomesOfBeasts = 2412,
    /// What the animals with a temper do.
    Beasts = 2413,
    /// Who lives beside the streets, and what they do there.
    Townsfolk = 1225,
    /// The weather and the clouds of each day.
    Weather = 5463,
    /// Which roads and buildings get better or worse.
    Town = 2612,
    /// Who minds the rain, and how much.
    MindsTheRain = 1512,
    /// When the fish that speaks shows itself.
    TalkingFish = 1959,
    /// Who tells of that fish, and when.
    Legend = 1960,
    /// How many clients the rich quarters have on each day.
    BusyQuarters = 2614,
    /// Who has to get to the hospital at once.
    Urgent = 911,
}

impl Behaviour {
    /// Whether it stays as it is when the player comes back to the game. A new start must not move
    /// the home of a dog or the rain of this afternoon. Anything else is drawn again, so that
    /// nobody learns a start by heart.
    #[must_use]
    pub fn lasts(self) -> bool {
        match self {
            Self::RiderLooks
            | Self::HomesOfStrays
            | Self::Puddles
            | Self::Thefts
            | Self::PlacesOfCrossings
            | Self::HomesOfBeasts
            | Self::Town
            | Self::TalkingFish
            | Self::BusyQuarters
            | Self::Weather => true,
            Self::Strays
            | Self::Drinkers
            | Self::Barks
            | Self::Police
            | Self::Rides
            | Self::Strangers
            | Self::Sounds
            | Self::Parts
            | Self::Pieces
            | Self::Puffs
            | Self::Riders
            | Self::Colleagues
            | Self::Clients
            | Self::Urgent
            | Self::Crossings
            | Self::SecondClients
            | Self::Luggage
            | Self::Cars
            | Self::Townsfolk
            | Self::Shoppers
            | Self::Lightning
            | Self::Onlookers
            | Self::Beasts
            | Self::MindsTheRain
            | Self::Legend => false,
        }
    }
}

/// The seed of a game, and how often the player came back to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Seeds {
    /// 0 is the standard game.
    game: u64,
    starts: u32,
}

impl Seeds {
    /// The game that the tests and the measurements play: each behaviour uses its own number.
    pub const STANDARD: Self = Self { game: 0, starts: 0 };

    /// The first start of the game with this seed. The seed 0 gives [the standard
    /// game](Self::STANDARD).
    #[must_use]
    pub fn of_game(game: u64) -> Self {
        Self { game, starts: 0 }
    }

    /// The same game when the player comes back to it.
    #[must_use]
    pub fn next_start(self) -> Self {
        Self { starts: self.starts.wrapping_add(1), ..self }
    }

    /// The seed of this behaviour.
    #[must_use]
    pub fn of(self, what: Behaviour) -> u64 {
        self.with(what, what as u64)
    }

    /// The same for a behaviour that already has a seed of its own, such as one of a test. The
    /// standard game leaves that seed as it is.
    #[must_use]
    pub fn with(self, what: Behaviour, own: u64) -> u64 {
        if self.game == 0 {
            return own;
        }
        let start = if what.lasts() { 0 } else { u64::from(self.starts) };
        [what as u64, own, start].into_iter().fold(mixed(self.game), |seed, it| mixed(seed ^ it))
    }

    /// What the device keeps.
    #[must_use]
    pub fn to_text(self) -> String {
        format!("seed {}\nstarts {}\n", self.game, self.starts)
    }

    /// Reads [the text](Self::to_text). `None` when it holds no seed.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        let value = |name: &str| {
            text.lines().filter_map(|line| line.trim().split_once(' ')).find(|it| it.0 == name)
        };
        let game = value("seed")?.1.parse().ok()?;
        let starts = value("starts").and_then(|it| it.1.parse().ok()).unwrap_or_default();
        Some(Self { game, starts })
    }
}

/// Spreads a number over all numbers, so that neighbours have nothing in common (`SplitMix64`).
fn mixed(number: u64) -> u64 {
    let mut bits = number.wrapping_add(0x9E37_79B9_7F4A_7C15);
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    bits ^ (bits >> 31)
}

/// Which of `count` kinds has this turn. Each group of `count` turns has every kind once, in an
/// order of its own, and no kind has two turns in a row.
#[must_use]
pub fn kind_at_turn(seed: u64, turn: u32, count: u8) -> u8 {
    let count = count.max(1);
    let (group, place) = (turn / u32::from(count), turn % u32::from(count));
    let own_order = |group: u32| {
        let mut kinds: Vec<u8> = (0..count).collect();
        fastrand::Rng::with_seed(mixed(seed ^ u64::from(group) << 32)).shuffle(&mut kinds);
        kinds
    };
    let mut kinds = own_order(group);
    // Only the first two may change places, so with three kinds or more the last one is known.
    let before = group.checked_sub(1).and_then(|group| own_order(group).last().copied());
    if count > 2 && before == kinds.first().copied() {
        kinds.swap(0, 1);
    }
    kinds[place as usize]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn each_behaviour_of_each_game_has_a_seed_of_its_own() {
        let behaviours = [Behaviour::Weather, Behaviour::Riders, Behaviour::Clients];
        let seeds: HashSet<u64> = (1..=1_000)
            .flat_map(|game| behaviours.map(|what| Seeds::of_game(game).of(what)))
            .collect();
        assert_eq!(seeds.len(), 3_000);
    }

    #[test]
    fn a_new_start_keeps_what_lasts_and_draws_the_rest_again() {
        let first = Seeds::of_game(7);
        let second = first.next_start();
        assert_eq!(first.of(Behaviour::Weather), second.of(Behaviour::Weather));
        assert_ne!(first.of(Behaviour::Riders), second.of(Behaviour::Riders));
    }

    #[test]
    fn the_standard_game_uses_the_seeds_as_they_are() {
        let standard = Seeds::STANDARD.next_start();
        assert_eq!(standard.of(Behaviour::Weather), 5463);
        assert_eq!(standard.with(Behaviour::Riders, 5), 5);
    }

    #[test]
    fn the_seeds_come_back_from_their_text() {
        let seeds = Seeds::of_game(u64::MAX).next_start().next_start();
        assert_eq!(Seeds::from_text(&seeds.to_text()), Some(seeds));
        assert_eq!(Seeds::from_text("seed 9\nstarts many\n"), Some(Seeds::of_game(9)));
        for damaged in ["", "seed", "seed goat\nstarts 2"] {
            assert_eq!(Seeds::from_text(damaged), None);
        }
    }

    #[test]
    fn every_kind_has_as_many_turns_and_never_two_in_a_row() {
        for seed in 0..200 {
            let turns: Vec<u8> = (0..80).map(|turn| kind_at_turn(seed, turn, 8)).collect();
            for kind in 0..8 {
                assert_eq!(turns.iter().filter(|it| **it == kind).count(), 10);
            }
            assert!(turns.windows(2).all(|pair| pair[0] != pair[1]), "seed {seed}: {turns:?}");
        }
    }

    #[test]
    fn the_order_of_the_kinds_does_not_come_back() {
        let group = |number: u32| {
            (0..8).map(|turn| kind_at_turn(3, number * 8 + turn, 8)).collect::<Vec<_>>()
        };
        let orders: HashSet<_> = (0..20).map(group).collect();
        assert!(orders.len() > 18);
    }
}
