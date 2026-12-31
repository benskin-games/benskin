//! Rules of Benskin, free of any engine so thousands of days can run in a second.

pub mod night;
pub mod standards;

pub mod gears;
pub mod grass;

pub mod arena;
pub mod bandit;
pub mod bike_kind;
pub mod breakage;
pub mod bystander;
pub mod cars;
pub mod chase;
pub mod checkpoint;
pub mod climb;
pub mod clouds;
pub mod clutter;
pub mod colleagues;
pub mod comfort;
pub mod contact;
pub mod country;
pub mod crash;
pub mod crossing;
pub mod dam;
pub mod day;
pub mod destination;
pub mod dirt;
pub mod drench;
pub mod drink;
pub mod fallen_pole;
pub mod fare;
pub mod fatigue;
pub mod flight;
pub mod floors;
pub mod focus;
pub mod fog;
pub mod forest;
pub mod grove;
pub mod hazard;
pub mod hurry;
pub mod kick;
pub mod known;
mod layout;
pub mod lying;
pub mod map;
pub mod market;
pub mod market_day;
pub mod moving;
pub mod noise;
pub mod on_foot;
pub mod onlookers;
pub mod pair;
pub mod parts;
pub mod passenger;
pub mod power;
pub mod quality;
pub mod reaction;
pub mod region;
pub mod relief;
pub mod riding;
pub mod riverside;
pub mod runaway;
pub mod scrapyards;
pub mod seeds;
pub mod shock;
pub mod shop;
pub mod shortcut;
pub mod signs;
pub mod slip;
pub mod soil;
pub mod spots;
pub mod story;
pub mod strays;
pub mod suspension;
pub mod tariffs;
pub mod theft;
pub mod townsfolk;
pub mod traffic;
pub mod turbo;
pub mod verge;
pub mod waiting;
pub mod wallet;
mod warnings;
pub mod wash;
pub mod water;
pub mod watering;
pub mod way_home;
pub mod weather;
pub mod witnesses;
mod yards;

/// What an encounter costs the rider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Money paid, in FCFA.
    pub paid: i64,
    /// Repairs owed, in FCFA.
    pub repair: i64,
    /// Time lost, in seconds.
    pub delay: u32,
    /// Whether all the cash carried by the rider is gone.
    pub robbed: bool,
}
