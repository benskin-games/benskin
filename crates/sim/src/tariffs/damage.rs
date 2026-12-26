//! What a driver pays for what he knocks over.

use serde::Deserialize;

/// What a driver pays for the things that he knocks over in a yard.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YardTariffs {
    /// A pot, with what was in it.
    pub pot: i64,
    /// A wooden bench.
    pub bench: i64,
}

/// What a driver pays for a pole that he knocked over.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoleTariffs {
    /// The crew of the power company puts it up at once.
    pub repair: i64,
}
