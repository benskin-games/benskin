//! Whose ears everyone in the street has.

use super::Hearer;
use crate::{chase::Beast, crossing::Who, strays, watering::Guest};

impl From<Beast> for Hearer {
    fn from(beast: Beast) -> Self {
        match beast {
            Beast::Dog => Self::Dog,
            Beast::Goat => Self::Goat,
            Beast::Hen => Self::Fowl,
        }
    }
}

impl From<Guest> for Hearer {
    fn from(guest: Guest) -> Self {
        match guest {
            Guest::Pig => Self::Pig,
            Guest::Goat => Self::Goat,
            Guest::Dog => Self::Dog,
            Guest::Zebu => Self::Zebu,
        }
    }
}

impl From<strays::Kind> for Hearer {
    fn from(kind: strays::Kind) -> Self {
        match kind {
            strays::Kind::Cat => Self::Cat,
            strays::Kind::Duck => Self::Fowl,
            strays::Kind::Egret => Self::Egret,
            strays::Kind::Donkey => Self::Donkey,
            strays::Kind::Camel => Self::Camel,
            strays::Kind::Zebu => Self::Zebu,
            strays::Kind::Goat => Self::Goat,
        }
    }
}

impl Hearer {
    /// The ears of someone who crosses the road. A ball has none.
    #[must_use]
    pub fn who_crosses(who: Who) -> Option<Self> {
        match who {
            Who::Adult | Who::Herder | Who::Handcart => Some(Self::Person),
            Who::LeadingPupil | Who::Pupil | Who::Child => Some(Self::Child),
            Who::Zebu => Some(Self::Zebu),
            Who::Hen | Who::Chick => Some(Self::Fowl),
            Who::Ball => None,
        }
    }
}
