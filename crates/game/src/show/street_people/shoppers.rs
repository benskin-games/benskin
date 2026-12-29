//! Those who buy at the stalls and at the goods on the road: they go from heap to heap, and some only
//! talk. Who comes and what they do is in `benskin_sim::market_day`.

use benskin_sim::{
    map::Lot,
    market_day::{BEFORE_THE_GOODS, MAKES_ROOM, Shopper, share_at, shoppers},
    noise::Hearer,
    quality::Level,
    slip,
};
use bevy::{prelude::*, time::common_conditions::on_timer};

use super::{LOOKS_EVERY, STAYS_FOR, Worker};
use crate::{
    bike::{Bike, Driven},
    bystanders::{Astray, Bystander, ground_of},
    client::Passenger,
    figure::someone,
    footing::Footing,
    ground::Shape,
    neighbours::Neighbour,
    noise::Hears,
    on_foot::Player,
    onlookers,
    pedestrians::Pedestrian,
    quality::QualityChoice,
    seeds::{Behaviour, Seeds},
    town::{Beside, Built, Edition, Things},
    town_look::Look,
    view::CREAM,
    walking::{DrawnNear, Going, Model, StandIn, Standing, Variant, WAIT},
    weather::Day,
};

/// On the light levels they are models from this far, in metres.
const DRAWN: f32 = 12.0;
/// Nobody stands this near to a wall, a pole or a parked car, in metres.
const NEEDS: f32 = 0.35;
/// They make room for a bike that is this near and this fast, in metres and in metres per second.
const MAKES_ROOM_AT: f32 = 9.0;
const FAST: f32 = 1.5;
/// Someone this far behind the player counts as this many times further away, in metres.
const BEHIND: f32 = 6.0;
const COUNTS_BEHIND: f32 = 3.0;
/// How quickly they turn and step aside, per second.
const TURNS: f32 = 6.0;

/// Who shops at a market.
const WHO: [Model; 10] = [
    Model::Worker(Worker::StallOwner),
    Model::Pedestrian(Pedestrian::Mother),
    Model::Passenger(Passenger::Grandfather),
    Model::Worker(Worker::StallOwner),
    Model::Pedestrian(Pedestrian::StreetSeller),
    Model::Passenger(Passenger::Businesswoman),
    Model::Pedestrian(Pedestrian::Schoolboy),
    Model::Worker(Worker::StallOwner),
    // The goat owner would hold a goat that is not there.
    Model::Neighbour(Neighbour::Mason),
    Model::Pedestrian(Pedestrian::DressGirl),
];

/// Whether a fast bike may knock them over: no child, and nobody with a baby.
fn can_fall(who: Model) -> bool {
    match who {
        Model::Pedestrian(it) => matches!(it, Pedestrian::StreetSeller | Pedestrian::OldWoman),
        _ => true,
    }
}

/// Someone who shops, as a body on the ground.
#[derive(Component, Debug, Clone)]
struct Shops {
    rule: Shopper,
    /// The middle of the stall when they came. A broken stall leaves them where they are.
    stall: Transform,
    /// From its middle to the front of its goods, in metres.
    deep: f32,
    /// Tells them apart from the others at this stall.
    number: usize,
    /// From the goods to their feet, in metres.
    before: f32,
}

impl Shops {
    /// Where they stand, and which way they look, seen from above.
    fn place(&self) -> (Vec2, Vec2) {
        let doing = self.rule.does();
        let at = self.stall.transform_point(Vec3::new(doing.along, 0.0, self.deep + self.before));
        let looks = if doing.looks == 0.0 { Vec3::NEG_Z } else { Vec3::X * doing.looks };
        (at.xz(), (self.stall.rotation * looks).xz())
    }
}

pub(super) struct ShoppersPlugin;

impl Plugin for ShoppersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Seeds>()
            .add_systems(Startup, prepare)
            .add_systems(Update, come_and_go.run_if(on_timer(LOOKS_EVERY)))
            // `walking` then sees how fast they went.
            .add_systems(FixedUpdate, stroll.before(onlookers::watch));
    }
}

/// What stands in for everyone until their model is there.
#[derive(Resource)]
struct Plain(Mesh3d, MeshMaterial3d<StandardMaterial>);

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = Mesh3d(meshes.add(someone(0.0, CREAM)));
    commands.insert_resource(Plain(mesh, MeshMaterial3d(materials.add(Color::WHITE))));
}

/// How many are there at once on this level, and how near they are, in metres.
fn limits(level: Level) -> (usize, f32) {
    match level {
        Level::Least | Level::Light => (2, 20.0),
        Level::Medium => (14, 50.0),
        Level::Strong => (28, 80.0),
        Level::Full => (44, 110.0),
    }
}

type Place =
    (&'static Transform, Option<(&'static Built, &'static Edition)>, Option<&'static Beside>);
type AnyStall = (Or<(With<Built>, With<Beside>)>, Without<Shops>);

/// The nearest ones come, and those far away go. Nobody leaves while the player is near.
fn come_and_go(
    mut commands: Commands,
    (plain, seeds): (Res<Plain>, Res<Seeds>),
    (shape, day, things): (Res<Shape>, Res<Day>, Res<Things>),
    tier: Option<Res<QualityChoice>>,
    player: Player<Without<Shops>>,
    stalls: Query<Place, AnyStall>,
    there: Query<(Entity, &Shops, &Transform)>,
) {
    let (most, seen) = limits(tier.map_or(Level::Medium, |tier| tier.level()));
    let eye = player.place().translation.xz();
    let ahead = player.ahead();
    let turn = |at: Vec2| rank(at, eye, ahead);
    let share = share_at(day.hour());
    let new = stalls
        .iter()
        .filter(|it| it.0.translation.xz().distance(eye) < seen)
        .filter_map(|(place, built, beside)| {
            let look = match (built, beside) {
                (Some((kind, edition)), _) => Look::of(kind.0, edition.0),
                (_, Some(kind)) => Look::Beside(kind.0),
                _ => return None,
            };
            look.is_goods().then_some((*place, look.size()))
        })
        .flat_map(|(stall, size)| {
            let seed = seeds.with(Behaviour::Shoppers, number_of(stall.translation));
            let all = shoppers(size.x, seed).into_iter().enumerate();
            let (deep, before) = (size.z / 2.0, BEFORE_THE_GOODS);
            all.map(move |(number, rule)| Shops { rule, stall, deep, number, before })
        })
        .filter(|one| one.rule.comes(share))
        .filter(|one| {
            let is_same = |it: &Shops| it.number == one.number && it.stall == one.stall;
            !there.iter().any(|(_, it, _)| is_same(it))
        })
        .map(|one| (turn(one.place().0), Err(one)));
    let stay =
        there.iter().map(|(body, _, place)| (turn(place.translation.xz()) - STAYS_FOR, Ok(body)));
    let mut all: Vec<(f32, Result<Entity, Shops>)> = stay.chain(new).collect();
    all.sort_by(|one, other| one.0.total_cmp(&other.0));
    let few = all.iter().take(most).take_while(|it| it.0 < seen).count();
    for (_, one) in all.split_off(few) {
        if let Ok(body) = one {
            commands.entity(body).despawn();
        }
    }
    for one in all.into_iter().filter_map(|it| it.1.err()) {
        let (at, looks) = one.place();
        let is_free = |lot: Lot| !lot.grown(NEEDS).contains(at.x, at.y);
        if !things.solids_near(at, 12.0).all(is_free) {
            continue;
        }
        let number = (number_of(one.stall.translation) as usize).wrapping_add(one.number * 3);
        let model = WHO[number % WHO.len()];
        let number = (number % 251) as u8;
        let foot = Vec3::new(at.x, shape.0.height(at.x, at.y), at.y);
        let mut body = commands.spawn((
            Name::new("Shopper"),
            one,
            Transform::from_translation(foot).with_rotation(facing(looks)),
            Visibility::default(),
            Going::default(),
            DrawnNear(DRAWN),
            Hears::new(Hearer::Person, number.into()),
            Bystander { can_fall: can_fall(model), has_own_way: false },
        ));
        body.with_child((StandIn, plain.0.clone(), plain.1.clone()));
        let model = (model, Variant { coat: number / 10, number });
        if matches!(model.0, Model::Passenger(_)) {
            // Otherwise they would wave at the player.
            body.with_child((model, Standing(WAIT)));
        } else {
            body.with_child(model);
        }
    }
}

/// Who comes first: the nearest ones. Those behind the player go first, because nobody sees them leave.
pub(super) fn rank(at: Vec2, eye: Vec2, ahead: Vec2) -> f32 {
    let away = at.distance(eye);
    if (at - eye).dot(ahead) < -BEHIND { away * COUNTS_BEHIND } else { away }
}

/// Another number for each place.
fn number_of(at: Vec3) -> u64 {
    let part = |it: f32| (it * 4.0).round() as i64 as u64;
    part(at.x).wrapping_mul(7919).wrapping_add(part(at.z).wrapping_mul(104_729)) >> 1
}

/// Turns someone whose front is at `+z` to look this way.
fn facing(looks: Vec2) -> Quat {
    Quat::from_rotation_y(f32::atan2(looks.x, looks.y))
}

type OnlyTheBike = (With<Bike>, Without<Shops>);

/// They go from heap to heap. When a bike comes, they stop and step closer to the goods. Nobody walks
/// into a bike that stands there.
fn stroll(
    (time, shape, footing): (Res<Time>, Res<Shape>, Footing),
    bike: Single<(&Transform, &Driven), OnlyTheBike>,
    mut people: Query<(&mut Shops, &mut Transform), Without<Astray>>,
) {
    let seconds = time.delta_secs();
    let (bike, came) = *bike;
    let taken = ground_of(bike);
    let blend = 1.0 - (-TURNS * seconds).exp();
    let ground = footing.now();
    for (mut shops, mut place) in &mut people {
        let near = place.translation.distance(bike.translation) < MAKES_ROOM_AT;
        let makes_room = near && came.0.length() > FAST;
        let before = if makes_room { MAKES_ROOM } else { BEFORE_THE_GOODS };
        shops.before += (before - shops.before) * blend;
        if !makes_room {
            let careful = slip::on_foot(ground.grip(place.translation));
            let before = near.then(|| shops.rule.clone());
            shops.rule.step(seconds * careful);
            let (at, _) = shops.place();
            if let Some(before) = before
                && taken.contains(at.x, at.y)
            {
                shops.rule = before;
            }
        }
        let (at, looks) = shops.place();
        if at.distance_squared(place.translation.xz()) > 1e-8 {
            place.translation = Vec3::new(at.x, shape.0.height(at.x, at.y), at.y);
        }
        place.rotation = place.rotation.slerp(facing(looks), blend);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_level_shows_more_shoppers_from_further() {
        for pair in Level::ALL.windows(2) {
            let (under, over) = (limits(pair[0]), limits(pair[1]));
            assert!(under.0 <= over.0 && under.1 <= over.1);
        }
    }

    #[test]
    fn children_and_a_mother_with_her_baby_never_fall() {
        let safe = WHO.into_iter().filter(|it| !can_fall(*it));
        let safe: Vec<_> = safe.collect();
        assert_eq!(
            safe,
            [Pedestrian::Mother, Pedestrian::Schoolboy, Pedestrian::DressGirl]
                .map(Model::Pedestrian)
        );
    }

    #[test]
    fn everyone_who_shops_can_walk() {
        assert!(WHO.iter().all(|it| it.walking().is_some()));
    }
}
