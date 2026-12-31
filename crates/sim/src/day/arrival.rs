//! How a client of a simulated day feels at the end of the ride.

use fastrand::Rng;

use crate::{comfort::Comfort, pair, parts::Broken, weather::Weather};

const ROUGH_ROAD_CHANCE: f32 = 0.25;
const ROUGH_ROAD_CHANCE_IN_THE_RAIN: f32 = 0.35;
const CARELESS_CHANCE: f32 = 0.3;
const BUMPS_ON_A_ROUGH_ROAD: u32 = 6;

/// A client on arrival, on a bike with this many clients. Drivers here differ by how they decide,
/// not by how they ride.
pub(super) fn on_arrival(
    rng: &mut Rng,
    weather: Weather,
    sheltered: bool,
    broken: Broken,
    turned_off: bool,
    is_dark: bool,
    clients: usize,
) -> Comfort {
    let chance = match weather {
        _ if turned_off => 1.0,
        Weather::Rain => ROUGH_ROAD_CHANCE_IN_THE_RAIN,
        Weather::Dry | Weather::StrongSun => ROUGH_ROAD_CHANCE,
    };
    let rough = rng.f32() < chance * broken.holes_hit(is_dark);
    let careless = rng.f32() < CARELESS_CHANCE;
    let mut client = Comfort::with_patience(
        weather.patience(sheltered) * broken.patience() * pair::patience(clients),
    );
    for _ in 0..BUMPS_ON_A_ROUGH_ROAD {
        let hardest = if rough && careless { 4.0 } else { 1.5 };
        client.jolt(broken.felt(pair::felt(rng.f32() * hardest, clients)));
    }
    client
}
