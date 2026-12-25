//! The people of the town, who live their lives beside the streets: they come out of a door, walk to
//! a shop, buy, meet friends and talk, cross the road when it is free, and go home.
//!
//! They live at [`Haunts`], the places where people stand. A busy street has more of them, and an
//! hour and the weather decide how many are out. Whoever is out belongs to a [`Company`] of one to
//! three people. Places are in metres, as `(x, z)` on the ground.

mod company;
mod haunts;
mod manners;
mod people;

pub use company::{Company, Does, Seen};
pub use haunts::{Haunt, HauntKind, Haunts};
pub use manners::{Member, Vehicle};
pub use people::{Walker, share_outside};

type Place = (f32, f32);

/// Someone who is out keeps their turn against others who come up only a little before them, or
/// people would come and go at each step of the player.
const STAYS: f32 = 0.5;

/// The numbers of the haunts that have people while the player is at `at`: those within `reach`
/// metres whose turn it is, and at most this many. `is_out` says who is there already.
#[must_use]
pub fn wanted(
    haunts: &Haunts,
    (at, reach): (Place, f32),
    most: usize,
    share: impl Fn(&Haunt) -> f32,
    is_out: impl Fn(usize) -> bool,
) -> Vec<usize> {
    let mut near: Vec<(f32, usize)> = haunts
        .around(at, 0.0, reach)
        .map(|number| {
            let haunt = &haunts.all()[number];
            let turn = haunt.turn / (haunt.crowd * share(haunt)).max(1e-3);
            (if is_out(number) { turn * STAYS } else { turn }, number)
        })
        .filter(|it| it.0 < 1.0)
        .collect();
    near.sort_by(|one, other| one.0.total_cmp(&other.0));
    near.truncate(most);
    near.into_iter().map(|it| it.1).collect()
}

fn minus(one: Place, other: Place) -> Place {
    (one.0 - other.0, one.1 - other.1)
}

fn length(of: Place) -> f32 {
    of.0.hypot(of.1)
}

/// Spreads a number over all numbers, so that neighbours have nothing in common (`SplitMix64`).
fn mixed(number: u64) -> u64 {
    let mut bits = number.wrapping_add(0x9E37_79B9_7F4A_7C15);
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    bits ^ (bits >> 31)
}

/// A share from 0 to 1 out of a seed.
fn share_of(seed: u64) -> f32 {
    (seed >> 48) as f32 / 65_536.0
}
