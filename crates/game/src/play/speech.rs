//! Who speaks on the street, and when. The lines are in `benskin_sim::story`, and
//! `speech_bubble.rs` shows them.
//!
//! One person speaks at a time. What happens now cuts small talk short, and small talk waits for a
//! silence.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    checkpoint::{Response, WATCHED},
    runaway::End,
    story::{Joke, Language, Line, Moment, PASSENGERS, said_at, strangers::Speaker},
    weather::Weather,
};
use bevy::{ecs::system::SystemParam, platform::collections::HashMap, prelude::*};

use crate::{
    bike::Bike,
    bike_motion::OnStand,
    client::{Bumped, Client, Passenger},
    crossing::Crosser,
    police::{BESIDE, Check},
    riders::OtherRider,
    rides::Travels,
    runaway::{ChaseOver, Flees, Runner},
    way_home::WalksHome,
    weather::Day,
};

/// The language of the menus.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spoken(pub Language);

impl Default for Spoken {
    /// French first: most players of the first cities read it.
    fn default() -> Self {
        Self(Language::Fr)
    }
}

/// The words for a player who reads `language`.
pub(crate) fn in_language(
    language: Language,
    french: &'static str,
    english: &'static str,
) -> &'static str {
    match language {
        Language::Fr => french,
        Language::En => english,
    }
}

/// Silence before a client complains about a bump, in seconds. A complaint that comes late no
/// longer belongs to its bump.
const AFTER_A_BUMP: f32 = 3.0;
/// Silence before any other small talk, in seconds.
const SILENCE: f32 = 8.0;
/// Silence before someone talks about the street, in seconds.
const LONG_SILENCE: f32 = 14.0;
/// A bike slower than this is stuck when someone is in its way, in metres per second.
const STUCK: f32 = 2.0;
/// How long the bike is stuck before the client says so, in seconds.
const STUCK_SECONDS: f32 = 3.0;
/// Whoever is this close is in the way, in metres.
const IN_THE_WAY: f32 = 12.0;
/// How long a client runs before they shout at the driver, in seconds.
const OUT_OF_BREATH: f32 = 4.0;
/// The mouth of an officer, above the ground, in metres.
const OFFICER_MOUTH: f32 = 1.7;

/// Where a voice comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Voice {
    /// A person, by the middle of their body.
    Person(Entity),
    /// A place that does not move.
    Place(Vec3),
}

/// A line that someone says now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Said {
    /// The line.
    pub line: &'static Line,
    /// When they say it.
    pub moment: Moment,
    /// Who says it.
    pub voice: Voice,
    seconds_left: f32,
}

/// Who has the word.
#[derive(Resource, Debug, Default)]
pub struct Speech {
    now: Option<Said>,
    /// How long nobody has spoken, in seconds.
    silence: f32,
    /// How often a joke was told, by its first line.
    told: HashMap<&'static str, usize>,
}

impl Speech {
    /// The line that someone says now.
    #[must_use]
    pub fn now(&self) -> Option<&Said> {
        self.now.as_ref()
    }

    /// Whether someone may say a line of this moment.
    fn is_free(&self, moment: Moment) -> bool {
        let silence = match moment {
            Moment::Bump => AFTER_A_BUMP,
            Moment::Street => LONG_SILENCE,
            _ => SILENCE,
        };
        !moment.is_small_talk() || (self.now.is_none() && self.silence >= silence)
    }

    /// Says the next line of this moment, when there is one and nobody speaks. Returns whether it
    /// did.
    pub(crate) fn say(
        &mut self,
        jokes: &'static [Joke],
        moment: Moment,
        voice: Voice,
        spoken: Spoken,
    ) -> bool {
        let joke = jokes.iter().find(|joke| joke.moment == moment);
        let Some(joke) = joke.filter(|_| self.is_free(moment)) else { return false };
        let turn = self.told.entry(joke.versions[0].fr).or_default();
        let Some(line) = said_at(jokes, moment, *turn) else { return false };
        *turn += 1;
        self.now = Some(Said { line, moment, voice, seconds_left: line.reading_time(spoken.0) });
        self.silence = 0.0;
        true
    }

    fn pass(&mut self, seconds: f32) {
        match &mut self.now {
            Some(said) => {
                said.seconds_left -= seconds;
                if said.seconds_left <= 0.0 {
                    self.now = None;
                }
            }
            None => self.silence += seconds,
        }
    }
}

/// What a passenger says. The lines have names and the models have trades: the groom would rather
/// watch the match, and the goat owner greets the whole town.
fn jokes_of(who: Passenger) -> &'static [Joke] {
    let name = match who {
        Passenger::LateStudent => "Didier",
        Passenger::MarketTrader => "Mme Eboa",
        Passenger::Grandfather => "Papa Émile",
        Passenger::Businesswoman => "Sandra",
        Passenger::Groom => "Jojo",
        Passenger::GoatOwner => "Mami Ngo",
        // Strangers have their own lines: see `strangers`.
        Passenger::ManInCap | Passenger::ManInOpenShirt => return &[],
    };
    PASSENGERS.iter().find(|passenger| passenger.name == name).map_or(&[], |found| found.jokes)
}

/// Everyone here speaks, in this order. Strangers come after them.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Talks;

/// Lets people speak.
pub struct SpeechPlugin;

impl Plugin for SpeechPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Speech>().add_systems(
            Update,
            (pass, clients_talk, runaways_talk, officers_talk)
                .chain()
                .in_set(Talks)
                .run_if(resource_exists::<Spoken>),
        );
    }
}

fn pass(
    time: Res<Time>,
    people: Query<()>,
    walkers: Query<(Entity, &WalksHome), Added<WalksHome>>,
    mut speech: ResMut<Speech>,
) {
    speech.pass(time.delta_secs());
    // A client who got off ends the line on foot.
    if let Some(said) = &mut speech.now
        && let Some((walker, _)) =
            walkers.iter().find(|(_, walks)| said.voice == Voice::Person(walks.client()))
    {
        said.voice = Voice::Person(walker);
    }
    // A client who has paid still ends the line when they are gone.
    let gone = |said: &Said| {
        let left = matches!(said.voice, Voice::Person(person) if !people.contains(person));
        left && said.moment != Moment::Paying
    };
    if speech.now().is_some_and(gone) {
        speech.now = None;
    }
}

type InTheWay = Or<(With<OtherRider>, With<Crosser>)>;

/// What a client sees of the street.
#[derive(SystemParam)]
struct Street<'w, 's> {
    day: Res<'w, Day>,
    bike: Single<'w, 's, (&'static Transform, &'static LinearVelocity), With<Bike>>,
    others: Query<'w, 's, &'static GlobalTransform, InTheWay>,
    parked: Query<'w, 's, (), (With<Bike>, With<OnStand>)>,
}

impl Street<'_, '_> {
    /// Whether the bike hardly moves, with someone in its way. A driver who got off is not in a jam.
    fn is_jammed(&self) -> bool {
        let (bike, velocity) = *self.bike;
        let near =
            |other: &GlobalTransform| other.translation().distance(bike.translation) < IN_THE_WAY;
        velocity.length() < STUCK && self.parked.is_empty() && self.others.iter().any(near)
    }

    fn rolls(&self) -> bool {
        self.bike.1.length() >= STUCK
    }
}

type OnTheBike = (Entity, &'static Passenger, Option<&'static Travels>, Option<&'static Flees>);

/// What a client has talked about on this ride.
#[derive(Default)]
struct Ride {
    paid: bool,
    rain: bool,
    looked_around: bool,
    /// How long the bike has been stuck, in seconds, until the client complains about this jam.
    stuck: f32,
}

fn clients_talk(
    time: Res<Time>,
    spoken: Res<Spoken>,
    street: Street,
    clients: Query<OnTheBike, With<Client>>,
    mut bumped: MessageReader<Bumped>,
    mut speech: ResMut<Speech>,
    mut rides: Local<HashMap<Entity, Ride>>,
) {
    let bumped = bumped.read().count() > 0;
    rides.retain(|client, _| clients.contains(*client));
    for (client, &who, travels, flees) in &clients {
        let (jokes, voice) = (jokes_of(who), Voice::Person(client));
        let mut say = |jokes, moment| speech.say(jokes, moment, voice, *spoken);

        let Some(ride) = rides.get_mut(&client) else {
            rides.insert(client, Ride::default());
            say(jokes, Moment::Boarding);
            continue;
        };
        if travels.is_some_and(Travels::has_arrived) && !ride.paid {
            ride.paid = true;
            say(jokes, Moment::Paying);
        }
        if flees.is_some_and(|flees| flees.clue().is_some()) && !ride.looked_around {
            ride.looked_around = true;
            say(Speaker::Runaway.jokes(), Moment::LooksAround);
        }
        if bumped {
            say(jokes, Moment::Bump);
        }
        ride.stuck = if street.is_jammed() { ride.stuck + time.delta_secs() } else { 0.0 };
        if ride.stuck >= STUCK_SECONDS && say(jokes, Moment::Traffic) {
            ride.stuck = f32::NEG_INFINITY;
        }
        if street.day.weather() == Weather::Rain && !ride.rain {
            ride.rain = say(jokes, Moment::Rain);
        }
        if street.rolls() {
            say(jokes, Moment::Street);
        }
    }
}

/// A client who jumped off shouts once more when the driver is still behind them.
fn runaways_talk(
    time: Res<Time>,
    spoken: Res<Spoken>,
    runners: Query<(Entity, &Runner)>,
    mut over: MessageReader<ChaseOver>,
    mut speech: ResMut<Speech>,
    mut chase: Local<Option<(Entity, f32)>>,
) {
    let caught = over.read().any(|over| over.end == End::Caught);
    let jokes = Speaker::Runaway.jokes();
    let Some((runner, state)) = runners.iter().next() else { return };
    let voice = Voice::Person(runner);
    let before = chase.filter(|(who, _)| *who == runner).map(|(_, seconds)| seconds);
    let seconds = before.map_or(0.0, |seconds| seconds + time.delta_secs());
    *chase = Some((runner, seconds));
    if before.is_none() {
        speech.say(jokes, Moment::Jumps, voice, *spoken);
    } else if caught {
        speech.say(jokes, Moment::Caught, voice, *spoken);
    } else if state.end().is_none() && before < Some(OUT_OF_BREATH) && seconds >= OUT_OF_BREATH {
        speech.say(jokes, Moment::Chased, voice, *spoken);
    }
}

/// An officer hails the driver once, then answers what the driver does.
fn officers_talk(
    spoken: Res<Spoken>,
    bike: Single<&Transform, With<Bike>>,
    checks: Query<(Entity, &Check, &Transform)>,
    mut speech: ResMut<Speech>,
    mut said: Local<Option<(Entity, Moment)>>,
) {
    for (entity, check, line) in &checks {
        let moment = match check.answer() {
            None if line.translation.distance(bike.translation) > WATCHED => continue,
            None => Moment::Hail,
            Some(Response::Stop) => Moment::Papers,
            Some(Response::Negotiate) => Moment::Bargain,
            Some(Response::Flee) => Moment::Fled,
        };
        if *said == Some((entity, moment)) {
            continue;
        }
        *said = Some((entity, moment));
        let mouth = Vec3::new(BESIDE * check.side(), OFFICER_MOUTH, 0.0);
        let voice = Voice::Place(line.transform_point(mouth));
        speech.say(Speaker::Officer(check.officer()).jokes(), moment, voice, *spoken);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOMEWHERE: Voice = Voice::Place(Vec3::ZERO);

    fn say(speech: &mut Speech, who: Passenger, moment: Moment) -> bool {
        speech.say(jokes_of(who), moment, SOMEWHERE, Spoken::default())
    }

    #[test]
    fn each_passenger_has_their_own_jokes() {
        let known = Passenger::ALL.into_iter().filter(|who| !who.is_stranger());
        let first: Vec<_> =
            known.map(|who| jokes_of(who).first().map(|joke| joke.versions[0].fr)).collect();
        for (at, joke) in first.iter().enumerate() {
            assert!(joke.is_some() && !first[..at].contains(joke), "{joke:?}");
        }
    }

    #[test]
    fn small_talk_waits_for_a_silence_and_the_rest_does_not() {
        let mut speech = Speech::default();
        assert!(!say(&mut speech, Passenger::Groom, Moment::Bump));
        assert!(say(&mut speech, Passenger::Groom, Moment::Boarding));
        assert!(!say(&mut speech, Passenger::Groom, Moment::Bump));
        speech.pass(6.0);
        assert!(speech.now().is_none());
        assert!(!say(&mut speech, Passenger::Groom, Moment::Bump));
        speech.pass(AFTER_A_BUMP);
        assert!(!say(&mut speech, Passenger::Groom, Moment::Traffic));
        assert!(say(&mut speech, Passenger::Groom, Moment::Bump));
        assert!(say(&mut speech, Passenger::LateStudent, Moment::Paying));
        assert_eq!(speech.now().map(|said| said.moment), Some(Moment::Paying));
    }

    #[test]
    fn a_client_who_comes_back_tells_another_version() {
        let mut speech = Speech::default();
        let lines = [(); 3].map(|()| {
            say(&mut speech, Passenger::Grandfather, Moment::Boarding);
            speech.now().map(|said| said.line.fr)
        });
        assert!(lines[0] != lines[1] && lines[1] != lines[2] && lines[0] != lines[2], "{lines:?}");
    }

    #[test]
    fn a_passenger_without_a_joke_leaves_the_word_to_others() {
        let mut speech = Speech::default();
        assert!(!say(&mut speech, Passenger::Groom, Moment::Paying));
        assert_eq!(speech.now(), None);
    }
}
