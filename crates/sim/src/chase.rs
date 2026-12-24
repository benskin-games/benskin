//! Dogs and goats who run after bikes and bite, and hens who go for people. Free of any engine.
//!
//! Places are `x`, `z` on the ground, in metres. Times are in seconds and speeds in metres per
//! second.
//!
//! Nobody is hurt. A bite takes a scrap of trousers, makes the bike wobble and slows it a little.
//! It costs no money, breaks nothing, and no client minds it. There are always two ways out: ride
//! faster than the animal, or stop. An animal only runs after what runs away.

use fastrand::Rng;

use crate::{
    contact::Wobble,
    crossing::{self, taken},
    map::{Area, HALF_WIDTH, Life, Map},
};

/// A place on the ground, or a way from one to another.
pub type Place = (f32, f32);

/// How long an animal looks at someone before it runs after them.
pub const WARNING: f32 = 0.6;
/// Speed that a bite takes from a bike. It is less than what a client minds: see `comfort`.
const TUG: f32 = 0.8;
/// How hard a bite turns the handlebars: as much as a touch between two bikes at this speed.
const SHAKE: f32 = 4.0;

/// A bike slower than this stands, and is no fun.
const STANDS: f32 = 1.0;
/// How long a bike stands before the animal goes home.
const BORED_AFTER: f32 = 1.2;
/// How long an animal rests at home before it runs after the next one.
const CALM: f32 = 25.0;
/// An animal goes home when it is this far from there.
const LEASH: f32 = 65.0;
/// This much farther than where it notices someone, an animal forgets them.
const FORGETS: f32 = 1.4;
/// How close to its place beside someone an animal must be to bite.
const REACH: f32 = 0.35;
/// An animal that bites and is this far from its place has lost its hold.
const LOSES_HOLD: f32 = 1.0;
/// It keeps up with whom it bites, up to this share of its running speed.
const HANGS_ON: f32 = 1.2;

/// Where an animal bites a bike: behind its middle and beside it, next to the feet.
const BESIDE_A_BIKE: (f32, f32) = (0.55, 0.72);
/// How far an animal that bites turns to the bike, as a share of the way ahead.
const TURNS_IN: f32 = 0.8;
/// Half the length and half the width of the ground of a bike where no animal stays.
const UNDER_A_BIKE: (f32, f32) = (1.15, 0.5);
/// How fast an animal jumps away from a bike.
const JUMPING: f32 = 8.0;
/// How close to the middle of a person a hen pecks.
const BESIDE_A_PERSON: f32 = 0.4;

/// Whoever comes this close to a hen attacks her, in her eyes.
const TOO_CLOSE: f32 = 1.2;
/// How often a calm hen looks for trouble.
const HEN_LOOKS_EVERY: f32 = 4.0;
/// How often a look of a hen ends in an attack.
const HEN_IS_CROSS: f32 = 0.3;

/// Between two animals along a street, about.
const SPACING: f32 = 110.0;
/// From the edge of the road to the place where an animal rests.
const BESIDE_THE_ROAD: f32 = 1.6;
/// Between two dogs who live together.
const PAIR: f32 = 1.8;
/// Half the free ground around an animal at rest.
const ROOM: f32 = 1.4;
/// No animal lives this close to where the player starts.
const CLEAR: f32 = 45.0;
/// From the place where people cross to the hen beside them.
const NEXT_TO: f32 = 4.0;
/// How many places are tried for one animal.
const TRIES: u8 = 12;

/// An animal with a temper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Beast {
    /// A stray dog. The fastest one.
    Dog,
    /// A goat with strong opinions about trousers.
    Goat,
    /// A hen. She only goes for people on foot.
    Hen,
}

impl Beast {
    /// Every animal.
    pub const ALL: [Self; 3] = [Self::Dog, Self::Goat, Self::Hen];

    /// Length in the direction it goes, height, and width, in metres.
    #[must_use]
    pub fn size(self) -> [f32; 3] {
        match self {
            Self::Dog => [1.05, 0.64, 0.22],
            Self::Goat => [0.95, 0.76, 0.3],
            Self::Hen => [0.4, 0.4, 0.25],
        }
    }

    /// Whom it runs after.
    #[must_use]
    pub fn hunts(self) -> Kind {
        match self {
            Self::Dog | Self::Goat => Kind::Bike,
            Self::Hen => Kind::Person,
        }
    }

    /// How fast it runs. A bike gets away at more than half its top speed.
    #[must_use]
    pub fn runs(self) -> f32 {
        match self {
            Self::Dog => 9.5,
            Self::Goat => 7.5,
            Self::Hen => 4.2,
        }
    }

    /// How fast it goes home.
    fn trots(self) -> f32 {
        match self {
            Self::Dog => 2.6,
            Self::Goat => 1.3,
            Self::Hen => 0.8,
        }
    }

    /// How far it notices someone.
    fn notices(self) -> f32 {
        match self {
            Self::Dog => 20.0,
            Self::Goat => 14.0,
            Self::Hen => 5.0,
        }
    }

    /// How long it runs before it is out of breath.
    fn breath(self) -> f32 {
        match self {
            Self::Dog => 7.0,
            Self::Goat => 5.0,
            Self::Hen => 6.0,
        }
    }

    /// How long it holds on when it bites, and how often it bites.
    fn bite(self) -> (f32, u8) {
        match self {
            Self::Dog => (1.1, 1),
            Self::Goat => (0.7, 1),
            Self::Hen => (0.35, 3),
        }
    }
}

/// What an animal can run after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Someone on a bike.
    Bike,
    /// Someone on foot.
    Person,
}

/// Someone near an animal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prey {
    /// Tells them apart from one step to the next.
    pub id: u64,
    /// On a bike or on foot.
    pub kind: Kind,
    /// Their middle.
    pub at: Place,
    /// How fast they go, and where to.
    pub velocity: Place,
    /// Where they look. Its length is 1.
    pub ahead: Place,
}

impl Prey {
    /// How far a place is ahead of them, and to their right.
    fn sees(&self, at: Place) -> (f32, f32) {
        let way = minus(at, self.at);
        (dot(way, self.ahead), dot(way, right_of(self.ahead)))
    }

    /// The place this far ahead of them and to their right.
    fn beside(&self, ahead: f32, right: f32) -> Place {
        plus(plus(self.at, times(self.ahead, ahead)), times(right_of(self.ahead), right))
    }

    /// Whether they come nearer to this place.
    fn comes_to(&self, at: Place) -> bool {
        dot(minus(at, self.at), self.velocity) > 0.0
    }
}

/// What just happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The animal starts to run after this one.
    Chases(u64),
    /// The animal bites this one.
    Bites(u64),
}

/// What an animal does now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// It is at home, and leaves everyone in peace for this much longer.
    Rests(f32),
    /// It stands and looks at someone, for this long.
    Watches(u64, f32),
    /// It runs after someone, for this long.
    Chases(u64, f32),
    /// It holds on to someone, for this long.
    Bites(u64, f32),
    /// It goes home.
    Returns,
}

/// One animal, where it is now.
#[derive(Debug, Clone)]
pub struct Animal {
    beast: Beast,
    home: Home,
    at: Place,
    facing: Place,
    phase: Phase,
    /// The side of the bike where it runs: 1 is the right, -1 the left.
    side: f32,
    /// How long the bike has stood still. Nobody bites it then.
    bored: f32,
    bites: u8,
    has_cloth: bool,
    rng: Rng,
}

impl Animal {
    /// An animal at home. The same seed and the same people always give the same steps.
    #[must_use]
    pub fn new(home: Home, seed: u64) -> Self {
        Self {
            beast: home.beast,
            home,
            at: home.at,
            facing: home.towards,
            phase: Phase::Rests(0.0),
            side: 1.0,
            bored: 0.0,
            bites: 0,
            has_cloth: false,
            rng: Rng::with_seed(seed),
        }
    }

    /// Which animal it is.
    #[must_use]
    pub fn beast(&self) -> Beast {
        self.beast
    }

    /// Where it is.
    #[must_use]
    pub fn at(&self) -> Place {
        self.at
    }

    /// Where it looks. The length is 1.
    #[must_use]
    pub fn facing(&self) -> Place {
        self.facing
    }

    /// What it does.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether it has a scrap of trousers in its mouth. It takes it home.
    #[must_use]
    pub fn has_cloth(&self) -> bool {
        self.has_cloth
    }

    /// Puts it back home at once. Only for an animal that nobody sees.
    pub fn go_home(&mut self) {
        *self = Self { rng: self.rng.clone(), ..Self::new(self.home, 0) };
    }

    /// Lets it act for some `seconds`. It never enters a place that is not free.
    pub fn step(
        &mut self,
        prey: &[Prey],
        is_free: impl Fn(Place) -> bool,
        seconds: f32,
    ) -> Option<Event> {
        let find = |id| prey.iter().find(|prey| prey.id == id);
        let mut event = None;
        self.phase = match self.phase {
            Phase::Rests(left) => match self.notice(prey, left, seconds) {
                Some(id) => Phase::Watches(id, 0.0),
                None => Phase::Rests((left - seconds).max(0.0)),
            },
            Phase::Watches(id, since) => match find(id) {
                Some(prey) if self.sees(prey) => {
                    self.face(minus(prey.at, self.at));
                    if since < WARNING || (prey.kind == Kind::Bike && prey.comes_to(self.at)) {
                        Phase::Watches(id, since + seconds)
                    } else {
                        event = Some(Event::Chases(id));
                        (self.bored, self.bites) = (0.0, 0);
                        self.side = side(prey.sees(self.at).1);
                        Phase::Chases(id, 0.0)
                    }
                }
                _ => Phase::Rests(0.0),
            },
            Phase::Chases(id, since) => match find(id) {
                Some(prey) if !self.gives_up(prey, since, seconds) => {
                    let place = self.biting_place(prey);
                    self.go(place, self.beast.runs(), &is_free, seconds);
                    if self.bored == 0.0 && distance(self.at, place) < REACH {
                        event = Some(Event::Bites(id));
                        self.bites += 1;
                        self.has_cloth = self.beast != Beast::Hen;
                        Phase::Bites(id, 0.0)
                    } else {
                        Phase::Chases(id, since + seconds)
                    }
                }
                _ => Phase::Returns,
            },
            Phase::Bites(id, since) => self.hold(find(id), since, &is_free, seconds),
            Phase::Returns => {
                self.go(self.home.at, self.beast.trots(), &is_free, seconds);
                if distance(self.at, self.home.at) < 0.05 {
                    self.has_cloth = false;
                    self.at = self.home.at;
                    self.facing = self.home.towards;
                    Phase::Rests(CALM)
                } else {
                    Phase::Returns
                }
            }
        };
        self.jump_aside(prey, seconds);
        event
    }

    /// Whom it looks at next, once it is calm.
    fn notice(&mut self, prey: &[Prey], left: f32, seconds: f32) -> Option<u64> {
        let far = |prey: &&Prey| distance(prey.at, self.at);
        let nearest = prey
            .iter()
            .filter(|prey| self.sees(prey) && far(prey) < self.beast.notices())
            .filter(|prey| prey.kind == Kind::Person || length(prey.velocity) > STANDS)
            .min_by(|one, other| far(one).total_cmp(&far(other)))?;
        let (id, far) = (nearest.id, far(&nearest));
        if left > 0.0 {
            return None;
        }
        let attacks = self.beast != Beast::Hen
            || far < TOO_CLOSE
            || self.rng.f32() < HEN_IS_CROSS * seconds / HEN_LOOKS_EVERY;
        attacks.then_some(id)
    }

    /// Whether this is someone it runs after, near enough to be remembered.
    fn sees(&self, prey: &Prey) -> bool {
        prey.kind == self.beast.hunts()
            && distance(prey.at, self.at) < FORGETS * self.beast.notices()
    }

    fn gives_up(&mut self, prey: &Prey, since: f32, seconds: f32) -> bool {
        let stands = prey.kind == Kind::Bike && length(prey.velocity) < STANDS;
        self.bored = if stands { self.bored + seconds } else { 0.0 };
        self.bored >= BORED_AFTER
            || since >= self.beast.breath()
            || distance(self.at, self.home.at) > LEASH
    }

    /// Where it must be to bite.
    fn biting_place(&self, prey: &Prey) -> Place {
        match prey.kind {
            Kind::Bike => {
                let (behind, beside) = BESIDE_A_BIKE;
                prey.beside(-behind, self.side * beside)
            }
            Kind::Person => {
                let away = minus(self.at, prey.at);
                plus(prey.at, times(unit(away).unwrap_or(prey.ahead), BESIDE_A_PERSON))
            }
        }
    }

    /// Runs along with the one it bites, then goes home, or bites again.
    fn hold(
        &mut self,
        prey: Option<&Prey>,
        since: f32,
        is_free: &impl Fn(Place) -> bool,
        seconds: f32,
    ) -> Phase {
        let (hold, most) = self.beast.bite();
        let Some(prey) = prey else { return Phase::Returns };
        let place = self.biting_place(prey);
        self.go(place, HANGS_ON * self.beast.runs(), is_free, seconds);
        match prey.kind {
            Kind::Bike => {
                let to_the_bike = times(right_of(prey.ahead), -self.side * TURNS_IN);
                self.face(plus(prey.ahead, to_the_bike));
            }
            Kind::Person => self.face(minus(prey.at, self.at)),
        }
        let lost = distance(self.at, place) > LOSES_HOLD;
        if since < hold && !lost {
            Phase::Bites(prey.id, since + seconds)
        } else if self.bites < most {
            Phase::Chases(prey.id, 0.0)
        } else {
            Phase::Returns
        }
    }

    /// Goes towards a place, along a wall if there is one.
    fn go(&mut self, to: Place, speed: f32, is_free: &impl Fn(Place) -> bool, seconds: f32) {
        let way = minus(to, self.at);
        let Some(direction) = unit(way) else { return };
        let step = times(direction, (speed * seconds).min(length(way)));
        let tries = [step, (step.0, 0.0), (0.0, step.1)];
        let next = tries.into_iter().filter(|&it| it != (0.0, 0.0));
        if let Some(step) = next.into_iter().find(|&step| is_free(plus(self.at, step))) {
            self.at = plus(self.at, step);
            self.face(step);
        }
    }

    fn face(&mut self, way: Place) {
        self.facing = unit(way).unwrap_or(self.facing);
    }

    /// No bike rides over an animal.
    fn jump_aside(&mut self, prey: &[Prey], seconds: f32) {
        let (long, wide) = UNDER_A_BIKE;
        for bike in prey.iter().filter(|prey| prey.kind == Kind::Bike) {
            let (ahead, right) = bike.sees(self.at);
            if ahead.abs() < long && right.abs() < wide {
                let step = (wide - right.abs()).min(JUMPING * seconds);
                self.at = bike.beside(ahead, right + step.copysign(right));
            }
        }
    }
}

/// Forward speed that a bite takes from a bike, with the same sign as `speed`. It never throws a
/// bike backwards.
#[must_use]
pub fn tug(speed: f32) -> f32 {
    TUG.min(speed.abs()).copysign(speed)
}

/// The handlebars of a bike whose rider is bitten on this side.
#[must_use]
pub fn wobble(on_the_left: bool) -> Wobble {
    Wobble::after_a_touch(SHAKE, on_the_left)
}

/// Where an animal lives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Home {
    /// Which animal.
    pub beast: Beast,
    /// Its place beside the road.
    pub at: Place,
    /// Where it looks: towards the road.
    pub towards: Place,
}

/// Where the animals of a map live: beside the road, where nothing else is. `parties` are those who
/// cross the main street, and the place along it where they do. A hen lives beside every other party
/// with people. No animal lives on the open road, where the police check.
#[must_use]
pub fn homes(map: &Map, seed: u64, parties: &[(crossing::Kind, f32)]) -> Vec<Home> {
    let mut rng = Rng::with_seed(seed);
    let mut taken = taken(map);
    taken.extend(parties.iter().map(|&(kind, along)| kind.ground(along)));
    let is_free = |at: Place| {
        let ground = Area::around(at, (ROOM, ROOM));
        length(at) > CLEAR
            && map.has_ground(at.0, at.1)
            && !taken.iter().any(|area| area.overlaps(&ground))
    };
    let mut homes: Vec<Home> = Vec::new();
    for &(_, along) in parties.iter().filter(|(kind, _)| kind.has_people()).step_by(2) {
        let sides = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];
        let mut places = sides
            .map(|(x, z)| (x * (HALF_WIDTH + BESIDE_THE_ROAD), along + z * NEXT_TO))
            .into_iter();
        if let Some(at) = places.find(|&at| is_free(at)) {
            homes.push(Home { beast: Beast::Hen, at, towards: (-side(at.0), 0.0) });
        }
    }
    let mut kinds = [Beast::Dog, Beast::Goat, Beast::Dog, Beast::Hen].into_iter().cycle();
    for street in map.streets.iter().filter(|street| street.life != Life::OpenRoad) {
        let count = (street.length() / SPACING) as u16;
        for number in 0..count {
            let Some(beast) = kinds.next() else { break };
            let with_a_friend = beast == Beast::Dog && number % 2 == 0;
            let place = (0..TRIES).find_map(|_| {
                let side = if rng.bool() { 1.0 } else { -1.0 };
                let along = (f32::from(number) + rng.f32()) * SPACING;
                let at = street.place(side, along, HALF_WIDTH + BESIDE_THE_ROAD);
                let is_alone = |home: &Home| distance(home.at, at) > SPACING / 4.0;
                (is_free(at) && homes.iter().all(is_alone)).then(|| (at, street.towards(side)))
            });
            let Some((at, towards)) = place else { continue };
            // Two dogs lie side by side along the road.
            let aside = times(right_of(towards), PAIR / 2.0);
            if with_a_friend {
                let both = [plus(at, aside), minus(at, aside)];
                homes.extend(both.map(|at| Home { beast, at, towards }));
            } else {
                homes.push(Home { beast, at, towards });
            }
        }
    }
    homes
}

/// What stops an animal that runs: houses, trunks and goods.
#[must_use]
pub fn walls(map: &Map) -> Vec<Area> {
    let buildings = map.buildings().into_iter().map(|building| building.area);
    buildings.chain(map.objects().iter().filter_map(|object| object.solid())).collect()
}

/// How far an animal can ever be from its home.
#[must_use]
pub fn farthest() -> f32 {
    LEASH + HANGS_ON * Beast::Dog.runs() * Beast::Dog.bite().0
}

fn plus(one: Place, other: Place) -> Place {
    (one.0 + other.0, one.1 + other.1)
}

fn minus(one: Place, other: Place) -> Place {
    (one.0 - other.0, one.1 - other.1)
}

fn times(way: Place, by: f32) -> Place {
    (way.0 * by, way.1 * by)
}

fn dot(one: Place, other: Place) -> f32 {
    one.0 * other.0 + one.1 * other.1
}

fn length(way: Place) -> f32 {
    way.0.hypot(way.1)
}

fn distance(one: Place, other: Place) -> f32 {
    length(minus(one, other))
}

fn unit(way: Place) -> Option<Place> {
    let length = length(way);
    (length > 1e-6).then(|| times(way, 1.0 / length))
}

/// To the right of someone who looks this way: `x` is to the right of `-z`.
fn right_of(ahead: Place) -> Place {
    (-ahead.1, ahead.0)
}

fn side(right: f32) -> f32 {
    1.0_f32.copysign(right)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{comfort, crossing, riding::TOP_SPEED};

    const STEP: f32 = 1.0 / 64.0;
    const HOME: Place = (5.6, 0.0);

    fn animal(beast: Beast) -> Animal {
        Animal::new(Home { beast, at: HOME, towards: (-1.0, 0.0) }, 7)
    }

    /// A bike that rides towards `-z` in the middle of the road.
    fn bike(z: f32, speed: f32) -> Prey {
        let (ahead, velocity) = ((0.0, -1.0), (0.0, -speed));
        Prey { id: 1, kind: Kind::Bike, at: (0.0, z), velocity, ahead }
    }

    fn person(x: f32, z: f32) -> Prey {
        let at = (x, z);
        Prey { id: 2, kind: Kind::Person, at, velocity: (0.0, 0.0), ahead: (1.0, 0.0) }
    }

    /// What an animal does in 30 seconds while a bike rides past. Its speed
    /// depends on where it is.
    fn ride_past(animal: &mut Animal, speed: impl Fn(f32) -> f32) -> Vec<Event> {
        let mut z = 40.0;
        (0..30 * 64)
            .filter_map(|_| {
                z -= speed(z) * STEP;
                animal.step(&[bike(z, speed(z))], |_| true, STEP)
            })
            .collect()
    }

    #[test]
    fn a_slow_bike_is_bitten_once_and_a_fast_one_gets_away() {
        for beast in [Beast::Dog, Beast::Goat] {
            let slow = ride_past(&mut animal(beast), |_| 5.0);
            assert_eq!(slow, [Event::Chases(1), Event::Bites(1)], "{beast:?}");
            let fast = ride_past(&mut animal(beast), |_| TOP_SPEED);
            assert_eq!(fast, [Event::Chases(1)], "{beast:?}");
        }
    }

    #[test]
    fn a_bike_that_stops_in_time_is_left_alone() {
        let speed = |z: f32| if z > -6.0 { TOP_SPEED } else { 0.0 };
        let mut dog = animal(Beast::Dog);
        // The dog gets there, sees that nobody runs, and goes home.
        assert_eq!(ride_past(&mut dog, speed), [Event::Chases(1)]);
        assert_eq!(dog.at(), HOME);
    }

    #[test]
    fn a_bike_that_stands_is_never_chased() {
        let mut dog = animal(Beast::Dog);
        assert!((0..64 * 20).all(|_| dog.step(&[bike(0.0, 0.0)], |_| true, STEP).is_none()));
    }

    #[test]
    fn everyone_is_warned_before_the_run() {
        let mut dog = animal(Beast::Dog);
        let mut warned = 0.0;
        let mut z = 40.0;
        while !matches!(dog.phase(), Phase::Chases(..)) {
            z -= TOP_SPEED * STEP;
            dog.step(&[bike(z, TOP_SPEED)], |_| true, STEP);
            if matches!(dog.phase(), Phase::Watches(..)) {
                assert_eq!(dog.at(), HOME);
                warned += STEP;
            }
        }
        assert!(warned >= WARNING, "{warned}");
        assert!(z < 0.0, "the dog ran in front of the bike, at {z}");
    }

    #[test]
    fn after_a_bite_it_takes_the_scrap_home_and_stays_calm() {
        let mut dog = animal(Beast::Dog);
        let mut z = 40.0;
        let mut carried = 0;
        while carried == 0 || dog.has_cloth() {
            z -= 5.0 * STEP;
            dog.step(&[bike(z, 5.0)], |_| true, STEP);
            carried += u32::from(dog.has_cloth());
        }
        assert!(carried > 64, "{carried}");
        assert_eq!((dog.at(), dog.has_cloth()), (HOME, false));
        // Another bike passes at once, in peace.
        z = 10.0;
        for _ in 0..64 * 4 {
            z -= 5.0 * STEP;
            assert_eq!(dog.step(&[bike(z, 5.0)], |_| true, STEP), None);
        }
    }

    #[test]
    fn no_client_minds_a_bite_and_no_bike_goes_backwards() {
        for speed in [0.0, 0.4, 5.0, -3.0, TOP_SPEED] {
            assert!(!comfort::is_felt(tug(speed)), "{speed}");
            assert!((speed - tug(speed)) * speed >= 0.0, "{speed}");
        }
        assert!(!wobble(true).is_over());
    }

    #[test]
    fn nobody_is_under_a_bike_for_long() {
        let mut dog = animal(Beast::Dog);
        dog.at = (0.1, 0.0);
        for _ in 0..8 {
            dog.step(&[bike(0.0, 0.0)], |_| true, STEP);
        }
        assert!(dog.at().0.abs() >= UNDER_A_BIKE.1 - 1e-3, "{:?}", dog.at());
    }

    #[test]
    fn a_wall_stops_an_animal() {
        let mut dog = animal(Beast::Dog);
        let wall = Area::around((3.0, 0.0), (0.5, 100.0));
        let is_free = |at: Place| !wall.contains(at.0, at.1);
        let mut z = 40.0;
        for _ in 0..64 * 30 {
            z -= 5.0 * STEP;
            assert!(!matches!(dog.step(&[bike(z, 5.0)], is_free, STEP), Some(Event::Bites(_))));
            assert!(is_free(dog.at()));
        }
    }

    #[test]
    fn a_hen_goes_for_whoever_steps_too_close_and_pecks_three_times() {
        let mut hen = animal(Beast::Hen);
        let events: Vec<_> = (0..64 * 8)
            .filter_map(|_| hen.step(&[person(HOME.0 - 1.0, 0.0)], |_| true, STEP))
            .collect();
        assert_eq!(events, [Event::Chases(2), Event::Bites(2), Event::Bites(2), Event::Bites(2)]);
    }

    #[test]
    fn a_hen_sometimes_goes_for_someone_who_only_stands_near() {
        let attacks = |seconds: usize| {
            let started = |seed: &u64| {
                let mut hen = animal(Beast::Hen);
                hen.rng = Rng::with_seed(*seed);
                (0..64 * seconds).any(|_| hen.step(&[person(2.0, 0.0)], |_| true, STEP).is_some())
            };
            (0..100_u64).filter(started).count()
        };
        assert!((10..60).contains(&attacks(5)), "{}", attacks(5));
        assert!(attacks(60) > 90, "{}", attacks(60));
    }

    #[test]
    fn hens_leave_bikes_alone_and_dogs_leave_people_alone() {
        assert!(ride_past(&mut animal(Beast::Hen), |_| 3.0).is_empty());
        let mut dog = animal(Beast::Dog);
        let someone = [person(HOME.0 - 1.0, 0.0)];
        assert!((0..64 * 20).all(|_| dog.step(&someone, |_| true, STEP).is_none()));
    }

    #[test]
    fn nobody_ever_goes_farther_than_promised() {
        let mut dog = animal(Beast::Dog);
        let mut z = 40.0;
        for _ in 0..64 * 20 {
            z -= 9.4 * STEP;
            dog.step(&[bike(z, 9.4)], |_| true, STEP);
            assert!(distance(dog.at(), HOME) <= farthest());
        }
    }

    #[test]
    fn homes_are_beside_the_road_with_every_animal_and_room_for_the_others() {
        let map = Map::first(56);
        let crossings = crossing::places(&map, 118, 12, 290.0, 30.0);
        let homes = homes(&map, 11, &crossings);
        assert!((12..=30).contains(&homes.len()), "{}", homes.len());
        for beast in Beast::ALL {
            assert!(homes.iter().any(|home| home.beast == beast), "no {beast:?}");
        }
        let beside_people = |home: &&Home| home.beast == Beast::Hen && home.at.0.abs() < 6.0;
        assert!(homes.iter().filter(beside_people).count() >= 2);
        let walls = walls(&map);
        for home in &homes {
            let (x, z) = home.at;
            assert!(walls.iter().all(|area| !area.contains(x, z)), "{home:?}");
            let on_a_road = |street: &crate::map::Street| {
                let place = street.locate(x, z);
                place.beyond == 0.0 && place.across.abs() < HALF_WIDTH
            };
            assert!(!map.streets.iter().any(on_a_road), "{home:?} is on the road");
        }
    }
}
