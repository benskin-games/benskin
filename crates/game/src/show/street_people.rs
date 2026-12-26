//! The people who work beside the street: a seller behind each stall, a cook at each grill and a
//! guard at each guarded villa after dark, the owner of the bike at the kiosk, and the mechanic.
//!
//! [`shoppers`] adds those who buy.
//!
//! Only the nearest ones are there: a street has more stalls than a phone can draw people.

mod mechanic;
mod seller;
mod shoppers;

pub(crate) use mechanic::WALKS as MECHANIC_WALKS;

use std::{f32::consts::FRAC_PI_2, time::Duration};

use benskin_sim::{
    clutter::Clutter, map::BuildingKind, market::Pitch, noise::Hearer, quality::Level,
};
use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::{
    bystanders::{Bystander, BystandersPlugin},
    counter,
    ground::Shape,
    noise::{self, Hears},
    officers::someone,
    on_foot::Player,
    parts::Workshop,
    purse::Kiosk,
    quality::QualityChoice,
    town::{Beside, Built, Edition},
    town_look::Look,
    view::{BIKE_RED, CREAM, RIPE_PLANTAIN, UNIFORM},
    walking::{DrawnNear, Going, Model, SIT, StandIn, Standing, Variant},
    weather::Day,
};

/// How often the game looks who is near.
const LOOKS_EVERY: Duration = Duration::from_millis(400);
/// Someone whose stall broke sells at the next one that stands this near, in metres.
const SAME_PLACE: f32 = 0.5;
/// Someone who is there stays until the player is this much further away, in metres.
const STAYS_FOR: f32 = 6.0;
/// On the light levels they are models from this far, in metres.
const DRAWN: f32 = 14.0;
/// The hour when those who work after dark come. A day ends in the night.
const EVENING: f32 = 18.0;

/// Someone who works beside the street.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Worker {
    /// She sells at a stall.
    StallOwner,
    /// He grills fish and meat after dark.
    GrillCook,
    /// He sits at the gate of a rich house at night.
    NightGuard,
    /// The player's bike is theirs, and they wait for the fee.
    BikeOwner,
    /// He repairs bikes at the workshop.
    Mechanic,
    /// He waits for work at the port, in the shirt of the dockers' team.
    Docker,
}

impl Worker {
    /// Everyone.
    pub const ALL: [Self; 6] = [
        Self::StallOwner,
        Self::GrillCook,
        Self::NightGuard,
        Self::BikeOwner,
        Self::Mechanic,
        Self::Docker,
    ];

    /// The name of their model.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::StallOwner => "stall-owner",
            Self::GrillCook => "grill-cook",
            Self::NightGuard => "night-guard",
            Self::BikeOwner => "bike-owner",
            Self::Mechanic => "mechanic",
            // Off duty, one of them rides a bike.
            Self::Docker => "rider-football",
        }
    }

    /// The textures of their other clothes.
    pub(crate) fn coats(self) -> &'static [&'static str] {
        match self {
            Self::StallOwner => &[
                "models/stall-owner-indigo-small.png",
                "models/stall-owner-sunday-small.png",
                "models/stall-owner-clay-small.png",
            ],
            Self::GrillCook => {
                &["models/grill-cook-white-small.png", "models/grill-cook-green-small.png"]
            }
            Self::NightGuard => {
                &["models/night-guard-navy-small.png", "models/night-guard-olive-small.png"]
            }
            // The player must know them again, and the dockers all play in one team.
            Self::BikeOwner | Self::Mechanic | Self::Docker => &[],
        }
    }

    fn is_at_work(self, hour: f32) -> bool {
        match self {
            Self::GrillCook | Self::NightGuard => hour >= EVENING,
            Self::StallOwner | Self::BikeOwner | Self::Mechanic | Self::Docker => true,
        }
    }

    /// The colour of the plain shape that stands in for them.
    fn color(self) -> Color {
        match self {
            Self::StallOwner => RIPE_PLANTAIN,
            Self::GrillCook | Self::Docker => BIKE_RED,
            Self::NightGuard | Self::Mechanic => UNIFORM,
            Self::BikeOwner => CREAM,
        }
    }
}

/// Where someone works, seen from the middle of a building whose front looks towards `+z`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Post {
    who: Worker,
    /// Their place, in metres: along the front, and before the middle.
    at: Vec2,
    /// Which way they look: 0 is the way of the front.
    turn: f32,
}

impl Post {
    const fn new(who: Worker, x: f32, z: f32) -> Self {
        Self { who, at: Vec2::new(x, z), turn: 0.0 }
    }

    /// Who works at this building. Nobody may stand in a table or a wall.
    fn at(kind: BuildingKind, edition: u8) -> Option<Self> {
        let Look::Building(kind, edition) = Look::of(kind, edition) else { return None };
        match (kind, edition) {
            (BuildingKind::Stall, 0) => Some(Self::new(Worker::StallOwner, 0.5, -0.5)),
            (BuildingKind::Stall, _) => Some(Self::new(Worker::StallOwner, -0.4, -0.5)),
            (BuildingKind::Goods, 0) => Some(Self::new(Worker::StallOwner, -1.9, -0.75)),
            (BuildingKind::Goods, 1) => Some(Self::new(Worker::StallOwner, -1.0, -0.5)),
            (BuildingKind::Goods, 3) => Some(Self::new(Worker::GrillCook, -1.9, -0.7)),
            (BuildingKind::Goods, 4) => Some(Self::new(Worker::StallOwner, 0.4, -0.75)),
            (BuildingKind::Goods, 5) => Some(Self::new(Worker::GrillCook, -2.2, -0.85)),
            (BuildingKind::Goods, 6) => Some(Self::new(Worker::StallOwner, 0.4, -0.8)),
            (BuildingKind::Terrace, 1) => Some(Self::new(Worker::GrillCook, -2.2, -0.6)),
            // Behind the counter.
            (BuildingKind::DockerBar, _) => Some(Self::new(Worker::StallOwner, -0.3, -1.05)),
            (BuildingKind::BeachTerrace, _) => Some(Self::new(Worker::StallOwner, -0.5, -4.55)),
            // In the lane that is closed, before the arm.
            (BuildingKind::PortGate, _) => Some(Self::new(Worker::NightGuard, 3.0, 4.2)),
            // Before what they load, and beside the cabin of a truck.
            (BuildingKind::PortGoods, _) => Some(Self::new(Worker::Docker, 0.3, 2.0)),
            (BuildingKind::OpenContainer, _) => Some(Self::new(Worker::Docker, 1.6, 2.0)),
            (BuildingKind::PortTruck, _) => Some(Self::new(Worker::Docker, -5.6, 1.9)),
            // In front of the wall, between the gate and the booth.
            (BuildingKind::Villa, 3) => Some(Self::new(Worker::NightGuard, 1.95, 6.55)),
            // In front of the railings, beside the gate.
            (BuildingKind::MinistryOffice, _) => Some(Self::new(Worker::NightGuard, 2.6, 11.3)),
            _ => None,
        }
    }

    /// She stands behind all that she spreads out in a street of traders.
    fn behind_a_pitch(kind: Clutter) -> Option<Self> {
        const FROM_THE_GOODS: f32 = 0.3;
        let behind = |pitch: Pitch| -pitch.size().1 / 2.0 - FROM_THE_GOODS;
        let Clutter::Market(pitch) = kind else { return None };
        Some(Self::new(Worker::StallOwner, 0.0, behind(pitch)))
    }

    /// The owner of the bike stands beside the kiosk and looks at the road, at its `-x`.
    fn beside_the_kiosk() -> Self {
        Self { turn: -FRAC_PI_2, ..Self::new(Worker::BikeOwner, -0.7, -1.7) }
    }

    /// The mechanic stands in front of the workshop, and looks at the road, at its `+x`.
    fn before_the_workshop() -> Self {
        Self { turn: FRAC_PI_2, ..Self::new(Worker::Mechanic, 2.1, 2.3) }
    }

    fn place(&self) -> Transform {
        Transform::from_xyz(self.at.x, 0.0, self.at.y)
            .with_rotation(Quat::from_rotation_y(self.turn))
    }
}

/// Someone who is at work, as a body on the ground. A bike can break a stall, but its seller stays:
/// only those at the kiosk and at the workshop are children of their workplace.
#[derive(Component, Debug, Clone, Copy)]
struct AtWork {
    post: Post,
    /// The stall, the villa, the kiosk or the workshop.
    workplace: Entity,
}

/// Shows the people who work beside the street.
pub struct StreetPeoplePlugin;

impl Plugin for StreetPeoplePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare)
            .add_systems(Update, come_and_go.run_if(on_timer(LOOKS_EVERY)))
            .add_systems(
                FixedUpdate,
                (
                    seller::shout.before(crate::bike::drive),
                    seller::start.after(noise::listen),
                    seller::calm_down,
                ),
            )
            .add_systems(Update, seller::shout_at_the_pieces)
            .add_plugins((BystandersPlugin, shoppers::ShoppersPlugin))
            .add_systems(Update, mechanic::notice_the_repair.after(counter::serve))
            .add_systems(FixedUpdate, mechanic::mend);
    }
}

/// What stands in for everyone until their model is there, and the chair of the guard.
#[derive(Resource)]
struct Looks {
    plain: [Handle<Mesh>; Worker::ALL.len()],
    paint: Handle<StandardMaterial>,
    chair: Handle<WorldAsset>,
}

fn prepare(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Looks {
        plain: Worker::ALL.map(|who| {
            let up = if who == Worker::NightGuard { -0.4 } else { 0.0 };
            meshes.add(someone(up, who.color()))
        }),
        paint: materials.add(Color::WHITE),
        chair: assets.load(GltfAssetLabel::Scene(0).from_asset("models/prop-chair-white.glb")),
    });
}

/// How many are there at once on this level, and how near they are, in metres.
fn limits(level: Level) -> (usize, f32) {
    match level {
        Level::Least | Level::Light => (2, 24.0),
        Level::Medium => (14, 60.0),
        Level::Strong => (24, 90.0),
        Level::Full => (36, 120.0),
    }
}

type Workplace = (
    Entity,
    &'static Transform,
    Option<(&'static Built, &'static Edition)>,
    Option<&'static Beside>,
    Has<Kiosk>,
    Has<Workshop>,
);
type AnyWorkplace = Or<(With<Built>, With<Beside>, With<Kiosk>, With<Workshop>)>;

/// The nearest ones come, and those far away go. Someone whose hours are over stays until the player
/// is far.
fn come_and_go(
    mut commands: Commands,
    looks: Res<Looks>,
    (shape, day): (Res<Shape>, Res<Day>),
    tier: Option<Res<QualityChoice>>,
    player: Player<Without<AtWork>>,
    places: Query<Workplace, AnyWorkplace>,
    there: Query<(Entity, &AtWork, &GlobalTransform)>,
) {
    let (most, seen) = limits(tier.map_or(Level::Medium, |tier| tier.level()));
    let (eye, ahead) = (player.place().translation.xz(), player.ahead());
    let has_a_place = |work: &AtWork| places.contains(work.workplace);
    let body_at = |place: Entity, at: Vec3| {
        let mine = there.iter().find(|(_, work, _)| work.workplace == place);
        // The traders put a broken stall back overnight.
        let waits = || {
            there.iter().find(|(_, work, body)| {
                !has_a_place(work) && body.translation().distance(at) < SAME_PLACE
            })
        };
        mine.or_else(waits).map(|it| it.0)
    };
    let mut near: Vec<_> = places
        .iter()
        .filter_map(|(entity, place, built, beside, is_kiosk, is_workshop)| {
            let post = match built {
                Some((built, edition)) => Post::at(built.0, edition.0)?,
                None if beside.is_some() => Post::behind_a_pitch(beside?.0)?,
                None if is_kiosk => Post::beside_the_kiosk(),
                None if is_workshop => Post::before_the_workshop(),
                None => return None,
            };
            let at = place.transform_point(Vec3::new(post.at.x, 0.0, post.at.y));
            let body = body_at(entity, at);
            let bonus = if body.is_some() { STAYS_FOR } else { 0.0 };
            let away = shoppers::rank(at.xz(), eye, ahead) - bonus;
            let works = body.is_some() || post.who.is_at_work(day.hour());
            (away < seen && works).then_some((away, entity, body, post, at, place))
        })
        .collect();
    near.sort_by(|one, other| one.0.total_cmp(&other.0));
    near.truncate(most);
    for (body, work, at) in &there {
        let stays = !has_a_place(work) && at.translation().xz().distance(eye) < seen + STAYS_FOR;
        if let Some(it) = near.iter().find(|it| it.2 == Some(body)) {
            commands.entity(body).insert(AtWork { post: it.3, workplace: it.1 });
        } else if !stays {
            commands.entity(body).despawn();
        }
    }
    for (_, building, _, post, at, place) in near.into_iter().filter(|it| it.2.is_none()) {
        let who = post.who;
        let sits = who == Worker::NightGuard;
        let mut stands = post.place();
        stands.translation.y = shape.0.height(at.x, at.z) - place.translation.y;
        // Two neighbours wear different clothes.
        let number = (at.x * 3.0 + at.z * 7.0).rem_euclid(251.0) as u8;
        let mut body = commands.spawn((
            Name::new("Street worker"),
            AtWork { post, workplace: building },
            stands,
            Visibility::default(),
            Going::default(),
            DrawnNear(DRAWN),
            Hears::new(Hearer::Person, number.into()),
        ));
        body.with_child((
            StandIn,
            Mesh3d(looks.plain[who as usize].clone()),
            MeshMaterial3d(looks.paint.clone()),
        ));
        if matches!(who, Worker::BikeOwner | Worker::Mechanic) {
            body.insert(ChildOf(building));
        } else {
            // A table leans with the ground. Its seller stands upright.
            let ahead = place.rotation * Vec3::Z;
            let upright = Quat::from_rotation_y(f32::atan2(ahead.x, ahead.z)) * stands.rotation;
            let foot = at.with_y(shape.0.height(at.x, at.z));
            body.insert(Transform::from_translation(foot).with_rotation(upright));
            if !sits {
                body.insert(Bystander { can_fall: true });
            }
        }
        let model = (Model::Worker(who), Variant { coat: number, number });
        if sits {
            body.with_child((model, Standing(SIT)));
            body.with_child((
                Name::new("Chair of the guard"),
                WorldAssetRoot(looks.chair.clone()),
                Transform::default(),
            ));
        } else {
            body.with_child(model);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cook_and_the_guard_come_after_dark() {
        for who in Worker::ALL {
            let is_late = matches!(who, Worker::GrillCook | Worker::NightGuard);
            assert_eq!([12.0, 20.0].map(|hour| who.is_at_work(hour)), [!is_late, true], "{who:?}");
        }
    }

    #[test]
    fn everyone_has_a_place_to_work() {
        let kinds = BuildingKind::ALL.into_iter();
        let posts = kinds.flat_map(|kind| (0..4).filter_map(move |it| Post::at(kind, it)));
        let all: Vec<_> = posts
            .chain([Post::beside_the_kiosk(), Post::before_the_workshop()])
            .map(|post| post.who)
            .collect();
        assert!(Worker::ALL.iter().all(|who| all.contains(who)));
    }

    #[test]
    fn a_higher_level_shows_more_people_from_further() {
        for pair in Level::ALL.windows(2) {
            let (under, over) = (limits(pair[0]), limits(pair[1]));
            assert!(under.0 <= over.0 && under.1 <= over.1);
        }
    }
}
