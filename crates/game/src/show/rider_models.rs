//! The models of the other riders, on their bikes and with their loads. Their arms and their heads
//! show what they are about to do.
//!
//! The soft shapes of [`riders_view`](crate::riders_view) stand in for them until everything is
//! loaded, and far away at the lightest level.

mod bikes;
mod in_water;
mod signals;

use std::f32::consts::FRAC_PI_2;

use benskin_sim::{quality::Level, traffic::Manner};
use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

pub(crate) use self::bikes::{Bikes, STOLEN, Shapes};
use self::{
    bikes::{
        Files, FineBikes, FineFile, Paint, WHEEL_RADIUS, build_bikes, build_fine_bikes, load,
        open_the_fine_bike,
    },
    signals::{find_the_limbs, signal},
};
use crate::{
    bike,
    bike_view::BETWEEN_THE_AXLES,
    client::Passenger,
    headlamp::HeadlampSwitch,
    mirror::Eye,
    quality::{self, QualityChoice},
    riders::{OtherRider, TaxiLook, load_behind},
    riders_view::{BIKE_COLORS, SIGNAL_GLOW, flashes},
    walking::{CARRIED, DrawnNear, Going, Keeps, Model, RIDE, STEER, StandIn, is_far},
};

/// How near a rider is at the lightest level before their model shows, in metres.
pub(crate) const NEAR: f32 = 28.0;
/// The same with a goat, which is a second model.
const NEAR_WITH_A_GOAT: f32 = 18.0;

/// Up to here, the highest level shows every bolt of a bike, in metres.
const FINE_WITHIN: f32 = 14.0;
/// A bike keeps its look until it is this share further away.
const KEEPS: f32 = 1.15;

/// The middle of the clip [`STEER`], where the handlebar is straight, in seconds.
pub(crate) const STRAIGHT: f32 = 0.5;
/// Who sits behind a rider with three clients, and how far their origin is behind the middle of
/// the bike, in metres. The first one sits right behind the rider.
const CLIENTS: [(Passenger, f32); 3] =
    [(Passenger::LateStudent, 0.57), (Passenger::Grandfather, 0.85), (Passenger::GoatOwner, 1.11)];
/// Height of the feet of a goat on a lap, above the ground, in metres.
const LAP: f32 = 0.72;

/// Who rides one of the other moto-taxis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RiderKind {
    /// In the shirt of a football team.
    Football,
    /// The rival, always faster.
    Rival,
    /// A woman.
    Woman,
    /// An old man who rode all his life.
    Elder,
}

impl RiderKind {
    /// Every kind.
    pub const ALL: [Self; 4] = [Self::Football, Self::Rival, Self::Woman, Self::Elder];

    /// The rider with this number. The same rider has another colour of bike four numbers later.
    pub(crate) fn of(number: u32) -> Self {
        let number = number as usize;
        Self::ALL[(number + number / BIKE_COLORS.len()) % Self::ALL.len()]
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Football => "rider-football",
            Self::Rival => "rider-rival",
            Self::Woman => "rider-woman",
            Self::Elder => "rider-elder",
        }
    }
}

/// Shows the models of the other riders. It needs `WalkingPlugin` and `RidersViewPlugin`.
pub struct RiderModelsPlugin;

impl Plugin for RiderModelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(
                Update,
                (
                    build_bikes.run_if(resource_exists::<Files>),
                    open_the_fine_bike.run_if(
                        resource_exists_and_changed::<QualityChoice>
                            .and_then(not(resource_exists::<FineBikes>)),
                    ),
                    build_fine_bikes.run_if(resource_exists::<FineFile>),
                    (dress, choose_the_bike, show_the_clients, in_water::show)
                        .chain()
                        .run_if(resource_exists::<Bikes>),
                    find_the_limbs,
                    turn_wheels,
                    shine,
                ),
            )
            .add_systems(
                PostUpdate,
                signal.after(AnimationSystems).before(TransformSystems::Propagate),
            );
    }
}

/// The bike of a rider, below the model of the rider.
#[derive(Component)]
pub(crate) struct Ridden(Paint);

/// How the model of a bike is turned below the model of its rider: that of a rider looks towards `z`,
/// and that of the bike towards `-x`.
pub(crate) const BIKE_TURNS: f32 = FRAC_PI_2;

impl Bikes {
    /// A bike of someone else, in the colour with this number.
    pub(crate) fn painted(&self, number: usize) -> Option<impl Bundle + use<>> {
        self.ridden(Paint { color: number % BIKE_COLORS.len(), has_mattress: false })
    }

    /// The bike with this paint, with its wheels. It goes below a model that looks towards `z`.
    pub(crate) fn ridden(&self, paint: Paint) -> Option<impl Bundle + use<>> {
        let [whole, _] = self.looks.get(&paint)?;
        let bike = Transform::from_rotation(Quat::from_rotation_y(BIKE_TURNS));
        let look =
            |mesh: &Handle<Mesh>| (Mesh3d(mesh.clone()), MeshMaterial3d(self.painted.clone()));
        let wheel = |at| (Wheel, look(&self.wheel), Transform::from_translation(at));
        let glass = (
            (Lit, SIGNAL_GLOW),
            Mesh3d(self.glass.clone()),
            MeshMaterial3d(self.glowing.clone()),
            Transform::from_translation(self.headlamp - Vec3::X * 0.06)
                .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
            Visibility::Hidden,
        );
        let parts = children![wheel(self.axles[0]), wheel(self.axles[1]), glass];
        Some((Ridden(paint), look(whole), bike, parts))
    }
}

/// A wheel that turns.
#[derive(Component)]
struct Wheel;

/// The glass of the headlamp, while it says "I keep my line".
#[derive(Component)]
struct Lit;

/// This rider has their models.
#[derive(Component)]
struct Dressed;

/// At the lightest level, the models of this rider show up to this distance, in metres. Three clients
/// are three more people: too many triangles for a slow phone.
fn near(manner: Manner) -> f32 {
    match manner {
        Manner::ThreeClients => 0.0,
        Manner::WithGoat => NEAR_WITH_A_GOAT,
        Manner::WithMattress | Manner::Ordinary | Manner::Hurried => NEAR,
    }
}

/// What stands in for a rider with three clients: near the player, and far away.
#[derive(Component)]
struct WithClients([Handle<Mesh>; 2]);

type HasShapes = (With<Going>, Without<Dressed>);

fn dress(
    mut commands: Commands,
    bikes: Res<Bikes>,
    riders: Query<(Entity, &TaxiLook, &Children), HasShapes>,
    shapes: Query<&Mesh3d, With<StandIn>>,
) {
    for (entity, rider, children) in &riders {
        let color = rider.number as usize % BIKE_COLORS.len();
        let paint = Paint { color, has_mattress: rider.manner == Manner::WithMattress };
        let Some(ridden) = bikes.ridden(paint) else { continue };
        let ground = Transform::from_xyz(0.0, -bike::SIZE.y / 2.0, -BETWEEN_THE_AXLES);
        let who = Model::Rider(RiderKind::of(rider.number));
        // Hidden until everyone on this bike is there.
        let shown = |model: Model, clip, at, place: Transform| {
            (model, Keeps { clip, at }, place, Visibility::Hidden)
        };
        let ahead = ground.with_rotation(who.ahead());
        let mut body = commands.entity(entity);
        body.insert((Dressed, DrawnNear(near(rider.manner))))
            .with_child((shown(who, STEER, Some(STRAIGHT), ahead), children![ridden]));
        match rider.manner {
            Manner::ThreeClients => {
                for (shape, far) in
                    children.iter().filter_map(|it| Some((it, shapes.get(it).ok()?)))
                {
                    let both = WithClients([bikes.with_clients[color].clone(), far.0.clone()]);
                    body.commands_mut().entity(shape).insert(both);
                }
                for (client, behind) in CLIENTS {
                    let seat = ahead.with_translation(ground.translation + Vec3::Z * behind);
                    body.with_child(shown(Model::Passenger(client), RIDE, Some(0.0), seat));
                }
            }
            Manner::WithGoat => {
                let lap = Vec3::new(0.0, ground.translation.y + LAP, load_behind(Manner::WithGoat));
                let across = Transform::from_translation(lap)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2));
                body.with_child(shown(Model::Goat, CARRIED, None, across));
            }
            Manner::WithMattress | Manner::Ordinary | Manner::Hurried => {}
        }
    }
}

/// The light levels show bikes with fewer triangles, in one piece with their wheels. The Medium level
/// does so for those who are far. The highest one shows the fine bike to who is close to it.
fn choose_the_bike(
    tier: Option<Res<QualityChoice>>,
    (bikes, fine): (Res<Bikes>, Option<Res<FineBikes>>),
    eye: Single<&GlobalTransform, Eye>,
    mut ridden: Query<(&Ridden, &GlobalTransform, &mut Mesh3d, &Children), Without<Wheel>>,
    mut wheels: Query<(&mut Visibility, &mut Mesh3d), With<Wheel>>,
) {
    let level = quality::now(tier);
    let fine = fine.filter(|_| level == Level::Full);
    for (ridden, place, mut mesh, children) in &mut ridden {
        let Some(looks) = bikes.looks.get(&ridden.0) else { continue };
        let distance = eye.translation().distance(place.translation());
        let is_low = level.is_light() || is_far(level, mesh.0 == looks[1], distance);
        let fine = fine.as_ref().and_then(|it| Some((it.looks.get(&ridden.0)?, &it.wheel)));
        let fine = fine.filter(|(look, _)| {
            distance < FINE_WITHIN * if mesh.0 == **look { KEEPS } else { 1.0 }
        });
        let (look, right) = fine.unwrap_or((&looks[usize::from(is_low)], &bikes.wheel));
        if mesh.0 != *look {
            mesh.0 = look.clone();
        }
        let seen = if is_low { Visibility::Hidden } else { Visibility::Inherited };
        for &child in children {
            if let Ok((mut visibility, mut wheel)) = wheels.get_mut(child) {
                visibility.set_if_neq(seen);
                wheel.set_if_neq(Mesh3d(right.clone()));
            }
        }
    }
}

/// The light levels never show the models of three clients, so what stands in for them has a better
/// bike near the player.
fn show_the_clients(
    eye: Single<&GlobalTransform, Eye>,
    mut shapes: Query<(&WithClients, &GlobalTransform, &mut Mesh3d)>,
) {
    for (WithClients([near, far]), place, mut mesh) in &mut shapes {
        let until = if mesh.0 == *near { NEAR * KEEPS } else { NEAR };
        let is_near = eye.translation().distance(place.translation()) < until;
        mesh.set_if_neq(Mesh3d(if is_near { near } else { far }.clone()));
    }
}

/// The wheels turn as far as the bike went.
fn turn_wheels(
    riders: Query<&Going>,
    parents: Query<&ChildOf>,
    mut wheels: Query<(Entity, &InheritedVisibility, &mut Transform), With<Wheel>>,
) {
    for (wheel, _, mut place) in wheels.iter_mut().filter(|it| it.1.get()) {
        let Some(going) = parents.iter_ancestors(wheel).find_map(|it| riders.get(it).ok()) else {
            continue;
        };
        place.rotation = Quat::from_rotation_z(going.way / WHEEL_RADIUS);
    }
}

fn shine(
    time: Res<Time>,
    riders: Query<(&OtherRider, &HeadlampSwitch)>,
    parents: Query<&ChildOf>,
    mut lamps: Query<(Entity, &mut Visibility), With<Lit>>,
) {
    for (lamp, mut look) in &mut lamps {
        let shines = parents.iter_ancestors(lamp).find_map(|it| riders.get(it).ok());
        let shines = shines.is_some_and(|(rider, headlamp)| {
            rider.signals().light && flashes(headlamp.0, time.elapsed_secs())
        });
        look.set_if_neq(if shines { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_differ_in_their_look() {
        for number in 0..16 {
            assert_ne!(RiderKind::of(number), RiderKind::of(number + 1));
        }
    }

    #[test]
    fn a_rider_with_the_same_colour_of_bike_is_someone_else() {
        for number in 0..4 {
            assert_ne!(RiderKind::of(number), RiderKind::of(number + 4));
        }
    }
}
