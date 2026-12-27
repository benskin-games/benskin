//! How long everything in a day takes.

use serde::Deserialize;

/// Durations in seconds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Durations {
    /// Length of a working day.
    pub day: u32,
    /// To find the next client and let them on and off. The way comes on top.
    pub ride: u32,
    /// How much sooner the next client comes in the rain.
    pub saved_by_rain: u32,
    /// Lost each time a client refuses the bike.
    pub refusal: u32,
    /// The driver ties the things of someone who moves on the rack.
    pub load: u32,
    /// He stops on the way to tie loose ropes again.
    pub tie: u32,
    /// He goes back for a thing that fell.
    pub fetch: u32,
    /// How long the client on board waits while a second one gets on.
    pub board: u32,
    /// One purchase at the counter.
    pub shop_visit: u32,
    /// The longest chase after a client who fled.
    pub chase: u32,
    /// The detour to a mobile money kiosk, and the wait there.
    pub deposit: u32,
    /// One visit to the repair shop, however many parts are broken.
    pub repair: u32,
    /// How long the driver counts the money at a counter.
    pub pay: u32,
    /// How long the driver mends one small part himself.
    pub mend: u32,
    /// The time of the day that one glass at a bar takes.
    pub glass: u32,
    /// The way around a police check, over a bad road.
    pub detour: u32,
    /// Looking for colleagues to park beside, and the walk from there.
    pub park: u32,
    /// The wait for the old bike of the owner, after a theft.
    pub new_bike: u32,
    /// The way home in the evening.
    pub way_home: u32,
    /// How much sooner a client comes where other riders look for one too.
    pub saved_by_a_crowd: u32,
    /// The wait for another client, after another rider took the first one.
    pub next_client: u32,
    /// How long the driver helps a rider who has broken down.
    pub help: u32,
    /// Looking for another client, after the driver refused a stranger.
    pub search: u32,
    /// The detour to a lit crossroads that is near.
    pub lights_near: u32,
    /// The same for one that is far.
    pub lights_far: u32,
    /// Lost when a bandit takes the cash.
    pub robbery: u32,
    /// What a shortcut through a yard saves.
    pub shortcut: u32,
    /// Lost when a shortcut is closed, and the driver has to turn back.
    pub turn_back: u32,
    /// How long the crew needs to put up a pole.
    pub raise_pole: u32,
    /// The way around a street that a pole closes.
    pub around_pole: u32,
    /// How long the washer needs for a bike.
    pub wash: u32,
}
