//! The cats, ducks, egrets, donkeys and the camel beside the streets, and the zebus and goats of the
//! cattle markets. Their rule is in `benskin_sim::strays`. They change nothing in the ride, so the light
//! levels only show those of the markets, and never load the models of the others.

use avian3d::prelude::{LinearVelocity, TransformInterpolation};
use benskin_sim::{
    map::{Area, Map},
    strays::{Animal, Home, Kind, homes},
    watering::Passing,
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    chase::{self, Chaser},
    crossing::{Crossing, RealBike},
    floored::Floored,
    footing::Footing,
    games::OpenGame,
    ground::{Shape, Town},
    noise::{self, Hears},
    on_foot::OnFoot,
    quality::QualityChoice,
    seeds::{Behaviour, Seeds},
    stir::Wades,
    walking::{DrawnNear, Going, Model, Variant, ZEBU},
    work::Work,
};

/// Distance to the player under which a small animal and a large one are there and act, and distance
/// over which nobody sees them, in metres.
const SMALL: Band = Band { enter: 45.0, leave: 52.0 };
const LARGE: Band = Band { enter: 90.0, leave: 100.0 };
/// The same for a herd at a market: one sees the empty pens from afar.
const HERD: Band = Band { enter: 160.0, leave: 175.0 };
const HERD_WHEN_LIGHT: Band = Band { enter: 45.0, leave: 50.0 };
/// So many come to a new map in one frame.
const AT_ONCE: usize = 2;
/// How fast an animal turns, per second.
const TURNING: f32 = 5.0;
/// Half the ground that an animal with a temper keeps for itself, in metres.
const ROOM_OF_A_CHASER: f32 = 1.4;

/// Shows the animals beside the streets.
pub struct StraysPlugin;

impl Plugin for StraysPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                forget.run_if(resource_changed::<Town>),
                // They leave with their map, and the next one has its own. A new level brings them
                // all by itself.
                look_for_homes
                    .run_if(resource_changed::<Town>)
                    .run_if(not(resource_exists_and_changed::<QualityChoice>)),
                follow_the_tier.run_if(resource_exists_and_changed::<QualityChoice>),
                move_in,
            )
                .chain()
                .run_if(resource_exists::<QualityChoice>),
        )
        .init_resource::<MovesIn>()
        .init_resource::<Seeds>()
        // The homes keep away from those who cross and from the animals with a temper.
        .add_systems(
            OpenGame,
            (clear, follow_the_tier.run_if(resource_exists::<QualityChoice>))
                .chain()
                .after(chase::spawn),
        )
        .add_systems(FixedUpdate, live);
        // The rule moves them 64 times a second. This shows them moving smoothly on a fast screen.
        app.register_required_components::<Stray, TransformInterpolation>();
    }
}

/// An animal beside a street.
#[derive(Component)]
pub struct Stray {
    animal: Animal,
    near: bool,
    /// From where it shows on the level that it came for, and whether that is a light one.
    band: Band,
    is_light: bool,
}

impl Stray {
    /// Which animal it is.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.animal.kind()
    }
}

fn model(kind: Kind) -> Model {
    match kind {
        Kind::Cat => Model::Cat,
        Kind::Duck => Model::Duck,
        Kind::Egret => Model::Egret,
        Kind::Donkey => Model::Donkey,
        Kind::Camel => Model::Camel,
        Kind::Zebu => Model::Zebu,
        Kind::Goat => Model::Goat,
    }
}

/// How they stir the water that they walk through.
fn wades(kind: Kind) -> Wades {
    let (strength, stride) = match kind {
        Kind::Cat => (0.12, 0.2),
        Kind::Duck => (0.15, 0.12),
        Kind::Egret => (0.1, 0.25),
        Kind::Donkey | Kind::Zebu => (0.45, 0.4),
        Kind::Goat => (0.3, 0.3),
        Kind::Camel => (0.5, 0.6),
    };
    Wades { strength, stride }
}

fn band(kind: Kind, is_light: bool) -> Band {
    match kind {
        Kind::Zebu | Kind::Goat if is_light => HERD_WHEN_LIGHT,
        Kind::Zebu | Kind::Goat => HERD,
        Kind::Cat | Kind::Duck | Kind::Egret => SMALL,
        Kind::Donkey | Kind::Camel => LARGE,
    }
}

/// Another map has other homes.
fn forget(mut moves_in: ResMut<MovesIn>) {
    moves_in.known.clear();
}

/// In another game, other animals live beside the streets.
fn clear(mut commands: Commands, here: Query<Entity, With<Stray>>, mut moves_in: ResMut<MovesIn>) {
    *moves_in = MovesIn::default();
    here.iter().for_each(|stray| commands.entity(stray).despawn());
}

/// Whether a level can pay for these animals.
fn shows(is_light: bool, kind: Kind) -> bool {
    kind.is_for_sale() || !is_light
}

/// Who lives on the ground of a map already.
type Neighbours<'w, 's> =
    (Query<'w, 's, &'static Crossing>, Query<'w, 's, &'static Transform, With<Chaser>>);

/// The ground that these take.
fn ground_of((crossings, chasers): &Neighbours) -> Vec<Area> {
    let parties = crossings.iter().map(|party| party.kind().ground(party.along()));
    let room = (ROOM_OF_A_CHASER, ROOM_OF_A_CHASER);
    let others = chasers.iter().map(|it| Area::around((it.translation.x, it.translation.z), room));
    parties.chain(others).collect()
}

/// The animals of a map that the player just came to. Another thread looks for their homes, and then
/// they come a few at a time, so that no frame is late.
#[derive(Resource, Default)]
struct MovesIn {
    homes: Option<Work<Vec<(u16, Home)>>>,
    left: Vec<(u16, Home)>,
    /// All homes of this map in this game. To look for them takes a second, and no level changes them.
    known: Vec<(u16, Home)>,
}

/// All homes of a map. Each keeps its number, and so its coat, on every level.
fn numbered(map: &Map, seed: u64, others: Vec<Area>) -> Vec<(u16, Home)> {
    (0..).zip(homes(map, seed, others)).collect()
}

/// Those that a level shows.
fn shown(all: &[(u16, Home)], is_light: bool) -> Vec<(u16, Home)> {
    all.iter().filter(|(_, home)| shows(is_light, home.kind)).cloned().collect()
}

fn look_for_homes(
    (town, seeds): (Res<Town>, Res<Seeds>),
    neighbours: Neighbours,
    mut moves_in: ResMut<MovesIn>,
) {
    *moves_in = MovesIn::default();
    let (map, seed) = (town.0.clone(), seeds.of(Behaviour::HomesOfStrays));
    let others = ground_of(&neighbours);
    moves_in.homes = Some(Work::aside(move || numbered(&map, seed, others)));
}

fn move_in(
    mut commands: Commands,
    tier: Res<QualityChoice>,
    (shape, seeds): (Res<Shape>, Res<Seeds>),
    here: Query<(), With<Stray>>,
    mut moves_in: ResMut<MovesIn>,
) {
    let is_light = tier.level().is_light();
    if moves_in.homes.as_ref().is_some_and(Work::is_ready)
        && let Some(homes) = moves_in.homes.take()
    {
        // Another quality may have brought them all already.
        moves_in.known = homes.finish();
        moves_in.left = if here.is_empty() { shown(&moves_in.known, is_light) } else { Vec::new() };
    }
    let rest = moves_in.left.len().saturating_sub(AT_ONCE);
    for (number, home) in moves_in.left.drain(rest..) {
        bring(&mut commands, &shape, &seeds, (number, home), is_light);
    }
}

/// Brings the animals that this level can pay for.
fn follow_the_tier(
    mut commands: Commands,
    tier: Res<QualityChoice>,
    (town, shape, seeds): (Res<Town>, Res<Shape>, Res<Seeds>),
    neighbours: Neighbours,
    here: Query<(Entity, &Stray)>,
    mut moves_in: ResMut<MovesIn>,
) {
    let known = std::mem::take(&mut moves_in.known);
    *moves_in = MovesIn { known, ..default() };
    let is_light = tier.level().is_light();
    if !here.is_empty() && here.iter().all(|(_, stray)| stray.is_light == is_light) {
        return;
    }
    here.iter().for_each(|(stray, _)| commands.entity(stray).despawn());
    if moves_in.known.is_empty() {
        let seed = seeds.of(Behaviour::HomesOfStrays);
        moves_in.known = numbered(&town.0, seed, ground_of(&neighbours));
    }
    for home in shown(&moves_in.known, is_light) {
        bring(&mut commands, &shape, &seeds, home, is_light);
    }
}

fn bring(
    commands: &mut Commands,
    shape: &Shape,
    seeds: &Seeds,
    (number, home): (u16, Home),
    is_light: bool,
) {
    let animal = Animal::new(home, seeds.of(Behaviour::Strays) ^ u64::from(number));
    let kind = animal.kind();
    let (model, band) = (model(kind), band(kind, is_light));
    let scale = if kind == Kind::Zebu { ZEBU } else { 1.0 };
    let [variant, _] = number.to_le_bytes();
    commands
        .spawn((
            Name::new(format!("{kind:?}")),
            place(shape, &animal),
            Hears::new(kind, number.into()),
            wades(kind),
            DrawnNear(band.leave),
            Stray { animal, near: false, band, is_light },
            Going::default(),
            Visibility::Hidden,
        ))
        .with_child((
            model,
            Variant { number: variant, coat: variant },
            Transform::from_rotation(model.ahead()).with_scale(Vec3::splat(scale)),
        ));
}

/// Where an animal stands and looks.
fn place(shape: &Shape, animal: &Animal) -> Transform {
    let ((x, z), towards) = (animal.at(), animal.facing());
    Transform::from_xyz(x, shape.0.height(x, z) + animal.floor(), z)
        .looking_to(Vec3::new(towards.0, 0.0, towards.1), Vec3::Y)
}

type Driver<'w, 's> = Single<'w, 's, &'static Transform, (With<OnFoot>, Without<Stray>)>;

/// Lets every animal near the player act, and shows where it is.
fn live(
    (time, shape, footing): (Res<Time>, Res<Shape>, Footing),
    player: Single<&Transform, (With<Bike>, Without<Stray>)>,
    driver: Option<Driver>,
    bikes: Query<(&Transform, &LinearVelocity), (RealBike, Without<Stray>)>,
    mut strays: Query<(&mut Stray, &mut Transform, &mut Visibility, &Hears, Option<&Floored>)>,
) {
    let seconds = time.delta_secs();
    let flat = |way: Vec3| (way.x, way.z);
    let bikes: Vec<_> = bikes
        .iter()
        .map(|(place, velocity)| Passing {
            at: flat(place.translation),
            velocity: flat(velocity.0),
            ahead: flat(bike::heading(place)),
        })
        .collect();
    let driver = driver.map(|driver| flat(driver.translation));
    let ground = footing.now();
    for (mut stray, mut body, mut visibility, hears, floored) in &mut strays {
        let far = player.translation.xz().distance(body.translation.xz());
        let near = stray.band.is_near(stray.near, far);
        if near != stray.near {
            stray.near = near;
            *visibility = if near { Visibility::Inherited } else { Visibility::Hidden };
        }
        if near {
            stray.animal.goes_on(ground.grip(body.translation));
            if let Some(alert) = noise::begins([hears], seconds) {
                stray.animal.hears(alert.reaction, alert.at, alert.left);
            }
            let seconds = seconds * Floored::pace(floored);
            let blend = 1.0 - (-TURNING * seconds).exp();
            stray.animal.step(&bikes, driver, seconds);
            let next = place(&shape, &stray.animal);
            *body = next.with_rotation(body.rotation.slerp(next.rotation, blend));
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{
        quality::{Platform, Quality},
        relief::Relief,
    };

    use super::*;

    #[test]
    fn only_a_level_that_can_pay_for_them_has_animals_beside_the_streets() {
        let mut app = App::new();
        app.add_systems(Update, follow_the_tier)
            .init_resource::<Seeds>()
            .init_resource::<MovesIn>()
            .insert_resource(Town(Map::first(21)))
            .insert_resource(Shape(Relief::flat()));
        let mut count = |tier| {
            app.insert_resource(QualityChoice { tier, platform: Platform::Phone });
            app.update();
            app.world_mut().query::<&Stray>().iter(app.world()).count()
        };
        let only_the_market = count(Quality::Low);
        assert!((1..=30).contains(&only_the_market), "{only_the_market}");
        assert!(count(Quality::Medium) > 50 + only_the_market);
        assert_eq!(count(Quality::Low), only_the_market);
    }

    #[test]
    fn each_map_that_the_player_comes_to_has_its_animals() {
        let mut app = App::new();
        app.add_plugins(StraysPlugin)
            .insert_resource(Town(Map::first(21)))
            .insert_resource(Shape(Relief::flat()))
            .insert_resource(QualityChoice { tier: Quality::Medium, platform: Platform::Phone });
        // The second one is for the map, which nobody asked about while the tier was new.
        app.update();
        app.update();
        let world = app.world_mut();
        let animals: Vec<_> = world.query_filtered::<Entity, With<Stray>>().iter(world).collect();
        // They leave with their map.
        for animal in &animals {
            world.despawn(*animal);
        }
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&Stray>().iter(world).count(), 0, "nothing changed");
        world.insert_resource(Town(Map::first(21)));
        app.update();
        // They come a few at a time.
        let end = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let is_done = |it: &MovesIn| it.homes.is_none() && it.left.is_empty();
        while !is_done(app.world().resource()) && std::time::Instant::now() < end {
            app.update();
        }
        let world = app.world_mut();
        assert_eq!(world.query::<&Stray>().iter(world).count(), animals.len());
        assert!(animals.len() > 50);
    }
}
