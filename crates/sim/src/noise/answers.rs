//! What each noise means to each one who hears it, and what they do about it.
//!
//! People know what they hear. They come to see a crash and to help someone who was robbed, they run
//! from a dog, they look for an engine, and a horn only annoys them. Animals know nothing of this:
//! the louder a noise is, the more it frightens them.

use super::Source;

/// A noise must be this much louder than the street before anyone looks.
const OVER_THE_STREET: f32 = 8.0;
/// Nobody turns their head for less than this.
const LEAST: f32 = 58.0;

/// Someone who hears.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hearer {
    /// Someone on foot.
    Person,
    /// A child or a pupil.
    Child,
    /// Someone who rides or drives.
    Driver,
    /// A dog.
    Dog,
    /// A goat.
    Goat,
    /// A zebu.
    Zebu,
    /// A hen, a chick or a duck.
    Fowl,
    /// A cat.
    Cat,
    /// A white egret: the shyest of all.
    Egret,
    /// A donkey.
    Donkey,
    /// A camel.
    Camel,
    /// A pig.
    Pig,
}

/// What someone does. A later one takes their mind off an earlier one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reaction {
    /// They look where it comes from.
    Looks,
    /// It annoys them: they shake their head and throw an arm up.
    Grumbles,
    /// They start, and stop what they do.
    Starts,
    /// They start, and then want to see, to understand or to help.
    Comes,
    /// They get away from it.
    Flees,
}

impl Hearer {
    /// Everyone.
    pub const ALL: [Self; 12] = [
        Self::Person,
        Self::Child,
        Self::Driver,
        Self::Dog,
        Self::Goat,
        Self::Zebu,
        Self::Fowl,
        Self::Cat,
        Self::Egret,
        Self::Donkey,
        Self::Camel,
        Self::Pig,
    ];

    /// What this noise makes them do beyond a look, and how loud it must be where they are. The
    /// strongest comes first.
    fn answers(self, source: Source) -> [Option<(Reaction, f32)>; 2] {
        match self {
            Self::Person => [Self::person(source), None],
            Self::Child => [Self::child(source), None],
            Self::Driver => [Self::driver(source), None],
            _ => {
                let (starts, flees) = self.bears();
                let used = self.shrugs_off(source);
                [(Reaction::Flees, flees), (Reaction::Starts, starts)]
                    .map(|(reaction, least)| Some((reaction, least + used)))
            }
        }
    }

    fn person(source: Source) -> Option<(Reaction, f32)> {
        match source {
            Source::Crash => Some((Reaction::Comes, 84.0)),
            // Who hears "thief" helps at once.
            Source::Robbery => Some((Reaction::Comes, 74.0)),
            Source::Bark => Some((Reaction::Flees, 82.0)),
            Source::Horn => Some((Reaction::Grumbles, 84.0)),
            Source::Splash => Some((Reaction::Grumbles, 70.0)),
            Source::Skid | Source::Shout | Source::Breaks => Some((Reaction::Starts, 84.0)),
            Source::Engine | Source::Call => None,
        }
    }

    /// A child never comes close to a crash, and fears dogs more.
    fn child(source: Source) -> Option<(Reaction, f32)> {
        match source {
            Source::Bark => Some((Reaction::Flees, 76.0)),
            Source::Splash => Some((Reaction::Grumbles, 70.0)),
            Source::Horn => Some((Reaction::Starts, 88.0)),
            Source::Engine | Source::Call => None,
            _ => Some((Reaction::Starts, 82.0)),
        }
    }

    /// Whoever drives goes slower for what tells of danger on the road.
    fn driver(source: Source) -> Option<(Reaction, f32)> {
        matches!(source, Source::Crash | Source::Skid).then_some((Reaction::Starts, 90.0))
    }

    /// How loud a noise must be to make an animal start, and to make it flee.
    fn bears(self) -> (f32, f32) {
        match self {
            Self::Dog => (84.0, 100.0),
            Self::Goat => (80.0, 92.0),
            Self::Zebu => (86.0, 98.0),
            Self::Fowl => (76.0, 86.0),
            Self::Cat => (76.0, 84.0),
            Self::Egret => (72.0, 80.0),
            Self::Donkey => (84.0, 96.0),
            Self::Camel => (88.0, 102.0),
            Self::Pig => (82.0, 92.0),
            Self::Person | Self::Child | Self::Driver => (f32::INFINITY, f32::INFINITY),
        }
    }

    pub(super) fn is_animal(self) -> bool {
        !matches!(self, Self::Person | Self::Child | Self::Driver)
    }

    /// How much weaker a noise seems to the animals that hear it all day.
    fn shrugs_off(self, source: Source) -> f32 {
        match source {
            Source::Horn => 4.0,
            // The dogs of a street talk to each other all night.
            Source::Bark if self == Self::Dog => 6.0,
            Source::Bark => 14.0,
            Source::Shout | Source::Robbery | Source::Call | Source::Engine => 6.0,
            Source::Crash | Source::Skid | Source::Breaks | Source::Splash => 0.0,
        }
    }

    /// Whether the next one seems weaker. The next horn annoys people as much as the first one.
    pub(super) fn gets_used_to(self, source: Source) -> bool {
        self.is_animal() && matches!(source, Source::Horn | Source::Bark | Source::Engine)
    }

    /// What they do about a noise that is this loud where they are, and how much louder it is than
    /// it has to be.
    pub(super) fn reacts(
        self,
        source: Source,
        loud: f32,
        background: f32,
    ) -> Option<(Reaction, f32)> {
        // Riders answer a horn in their own way: `traffic` tells how.
        if self == Self::Driver && source == Source::Horn {
            return None;
        }
        let used = if self.is_animal() { self.shrugs_off(source) } else { 0.0 };
        let looks = (background + OVER_THE_STREET).max(LEAST) + used;
        self.answers(source)
            .into_iter()
            .flatten()
            .chain([(Reaction::Looks, looks)])
            .find(|&(_, least)| loud >= least)
            .map(|(reaction, least)| (reaction, loud - least))
    }
}
