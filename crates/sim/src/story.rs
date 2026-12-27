//! Lines spoken by the six passengers and by [`ROSINE`], in French and English. Those of officers, bandits,
//! runaway clients, other riders, the owners of yards and people who move house are in [`strangers`].
//!
//! Each joke comes in three versions: the team keeps one or none. French comes
//! first; the English line is written as its own joke, not as a translation.
//! A line with a word that waits for a local confirmation sets `unsure`.

pub mod bites;
mod didier;
mod jojo;
mod mami_ngo;
mod mme_eboa;
mod papa_emile;
pub mod river;
mod rosine;
mod sandra;
pub mod strangers;

pub use rosine::ROSINE;

/// A language the game speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// French, as spoken in Douala.
    Fr,
    /// English.
    En,
}

impl Language {
    /// Both languages, French first.
    pub const ALL: [Self; 2] = [Self::Fr, Self::En];
}

/// When someone says a joke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    /// Climbing on the bike.
    Boarding,
    /// Stuck in traffic.
    Traffic,
    /// After a bump or a pothole.
    Bump,
    /// Under the rain.
    Rain,
    /// Rolling past the street and its market.
    Street,
    /// An animal has just bitten the driver.
    Bitten,
    /// Paying at the end of the ride.
    Paying,
    /// An officer waves the driver down.
    Hail,
    /// The driver stops, and the officer looks at the papers.
    Papers,
    /// The driver pulls over to bargain with the officer.
    Bargain,
    /// The driver rides through the check.
    Fled,
    /// A bandit says where to go.
    Destination,
    /// A bandit hears the price of the ride.
    Fare,
    /// The driver notices the bike that follows the bandit.
    SecondBike,
    /// The driver turns towards a lit crossroads, away from where the bandit wants to go.
    Rerouted,
    /// A client who will flee looks for a way off: the clue.
    LooksAround,
    /// The client jumps off without paying.
    Jumps,
    /// The driver rides after the client.
    Chased,
    /// The driver catches the client, who pays.
    Caught,
    /// Another rider has the client whom the driver wanted, and tells the driver.
    TakesTheClient,
    /// Another rider offers the client a lower price.
    Undercuts,
    /// Another rider tells the client that the driver's bike is worth nothing.
    Slanders,
    /// The driver takes a client whose turn it was with another rider.
    QueueJumped,
    /// Another rider meets a driver who is fair.
    GreetsColleague,
    /// Another rider meets a driver who is not.
    InsultsRival,
    /// Another rider warns the driver about a police check.
    WarnsOfCheck,
    /// The driver rides into a stranger's yard, and the owner steps aside.
    Trespasses,
    /// The driver knocks over a pot or a bench of the owner, and has to pay.
    KnocksOver,
    /// The one warning of the owner: the next time, the way is closed.
    LastWarning,
    /// The owner closed the way, and the driver has to find another one.
    WayClosed,
    /// Someone who moves house gets on with all their things.
    MovesHouse,
    /// The things on the rack lean: the last warning before one falls.
    LoadLeans,
    /// A thing falls from the rack, and lies on the road.
    LoadFalls,
    /// The driver puts it back on the rack.
    LoadPickedUp,
    /// Someone gets on with a large pig from the market.
    BringsAnAnimal,
    /// The pig struggles, and pulls the bike to one side.
    AnimalStruggles,
    /// The pig gets out of the ropes.
    AnimalFalls,
    /// The driver puts it back on the rack, alive and well.
    AnimalPickedUp,
    /// The fish that speaks calls a driver who never lost money to it.
    FishCalls,
    /// It calls one from whom it stole, with an excuse.
    FishExcuses,
    /// The driver stops, and it speaks of its great projects until it has the cash.
    FishPromises,
    /// The driver stops without any cash.
    FishLies,
    /// It has the cash, and says what it thinks of the driver.
    FishInsults,
    /// Someone who fishes holds it.
    FishPleads,
    /// The one who holds it.
    CatchesTheFish,
    /// Someone has heard of the fish.
    TellsOfTheFish,
    /// The same, once it is soup.
    TellsOfTheSoup,
}

impl Moment {
    /// Whether the line only fills a silence. Any other line belongs to what happens now, and may
    /// cut this one short.
    #[must_use]
    pub fn is_small_talk(self) -> bool {
        matches!(
            self,
            Self::Traffic
                | Self::Bump
                | Self::Rain
                | Self::Street
                | Self::GreetsColleague
                | Self::InsultsRival
                | Self::TellsOfTheFish
                | Self::TellsOfTheSoup
        )
    }
}

/// One version of a joke, in French and English.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// French line.
    pub fr: &'static str,
    /// English line, written as its own joke.
    pub en: &'static str,
    /// Whether a word of the line waits for a local confirmation.
    pub unsure: bool,
}

impl Line {
    /// The line in one language.
    #[must_use]
    pub fn in_language(&self, language: Language) -> &'static str {
        match language {
            Language::Fr => self.fr,
            Language::En => self.en,
        }
    }

    /// How long the line stays on the screen, in seconds: a rider reads it between two looks at
    /// the road.
    #[must_use]
    pub fn reading_time(&self, language: Language) -> f32 {
        let letters = self.in_language(language).chars().count();
        LOOK + letters as f32 / LETTERS_PER_SECOND
    }
}

/// Time to notice a line, in seconds.
const LOOK: f32 = 1.5;
/// A slow reader, who also rides.
const LETTERS_PER_SECOND: f32 = 15.0;

/// The line of this turn at this moment, or `None` when nobody has one. The versions follow each
/// other, so that a joke comes back as late as possible. A line that waits for a local confirmation
/// is never said.
#[must_use]
pub fn said_at(jokes: &'static [Joke], moment: Moment, turn: usize) -> Option<&'static Line> {
    let sure = || {
        let now = jokes.iter().filter(move |joke| joke.moment == moment);
        now.flat_map(|joke| &joke.versions).filter(|line| !line.unsure)
    };
    sure().nth(turn.checked_rem(sure().count())?)
}

/// A joke offered in three versions.
#[derive(Debug, Clone, Copy)]
pub struct Joke {
    /// When the passenger says it.
    pub moment: Moment,
    /// The three versions; the team keeps one or none.
    pub versions: [Line; 3],
}

/// One of the six passengers.
#[derive(Debug, Clone, Copy)]
pub struct Passenger {
    /// Name the player sees.
    pub name: &'static str,
    /// The one trait the player recognises by the second ride.
    pub habit: &'static str,
    /// Jokes this passenger tells.
    pub jokes: &'static [Joke],
}

impl Passenger {
    /// Every version of every joke, in order.
    pub fn lines(&self) -> impl Iterator<Item = &Line> + '_ {
        self.jokes.iter().flat_map(|joke| &joke.versions)
    }
}

/// The six passengers, in riding order.
pub const PASSENGERS: [Passenger; 6] = [
    mami_ngo::MAMI_NGO,
    didier::DIDIER,
    mme_eboa::MME_EBOA,
    papa_emile::PAPA_EMILE,
    jojo::JOJO,
    sandra::SANDRA,
];

#[cfg(test)]
mod tests;
