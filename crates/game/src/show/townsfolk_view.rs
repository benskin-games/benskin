//! The models of the people who live in the town, what they carry on their head, and how they move
//! their hands when they talk or buy.

use benskin_sim::{
    quality::Level,
    townsfolk::{Does, HauntKind, Walker},
};
use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    bones::{towards, turn},
    client,
    floored::Floored,
    mirror::Eye,
    neighbours::Neighbour,
    pedestrians::Pedestrian,
    quality::QualityChoice,
    sitting, startle,
    townsfolk::{Townsfolk, Townsperson},
    tumble,
    walking::{DrawnNear, Going, Model, Shown, Variant, looking},
};

/// How fast they turn, per second.
const TURNS: f32 = 6.0;
/// The top of the head, where a load lies.
const TOP: &str = "mixamorig:HeadTop_End";
/// A load sinks into the hair or the scarf a little, in metres.
const SINKS: f32 = 0.05;
/// Nobody sees a hand that moves further away than this, in metres.
const SEES_HANDS: f32 = 30.0;
/// How fast a hand goes up, and how fast it beats while someone talks, per second.
const LIFTS: f32 = 4.0;
const BEATS: f32 = 5.5;
/// Someone talks when this wave is high enough: its speed, and how high.
const TALKS: (f32, f32) = (0.9, 0.1);
/// Where the upper and the lower arm point, for someone who looks towards `z` and lifts the left one.
const UPPER: Vec3 = Vec3::new(0.28, -0.9, 0.3);
const LOWER: Vec3 = Vec3::new(-0.1, 0.35, 0.9);
/// Where the lower arm points over a row of tea, which is as high as a hand.
const PICKS: Vec3 = Vec3::new(-0.1, -0.2, 0.95);

/// What people carry on their head.
const LOADS: [&str; 4] =
    ["prop-basket-tomatoes", "prop-crate-oranges", "prop-basket-peppers", "prop-crate-mangoes"];

/// Shows the people of the town. It needs `WalkingPlugin`.
pub struct TownsfolkViewPlugin;

impl Plugin for TownsfolkViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                limit.run_if(resource_exists_and_changed::<QualityChoice>),
                dress,
                look,
                load_up,
                find_the_arms,
                sitting::find_the_legs,
            ),
        )
        .add_systems(
            PostUpdate,
            (sitting::sit, talk)
                .chain()
                .after(AnimationSystems)
                .before(startle::react)
                .before(tumble::bend)
                .before(TransformSystems::Propagate),
        );
    }
}

/// How many companies are out on this level, and how far from the player, in metres.
fn crowd(level: Level) -> (usize, f32) {
    match level {
        Level::Least => (5, 40.0),
        Level::Light => (7, 45.0),
        Level::Medium => (20, 65.0),
        Level::Strong => (70, 90.0),
        Level::Full => (120, 110.0),
    }
}

fn limit(choice: Res<QualityChoice>, mut folk: ResMut<Townsfolk>) {
    // An empty town stays empty.
    if folk.most == 0 {
        return;
    }
    let (most, reach) = crowd(choice.level());
    folk.set_if_neq(Townsfolk { most, reach, ..*folk });
}

/// Everyone who can be this kind of person. The first ones are there on every level: people with the
/// same model take no more draw calls than one.
fn cast(who: Walker) -> &'static [Model] {
    use Neighbour::{
        CocoaFarmer, Docker, Fisherman, Fishmonger, Hairdresser, KabaWoman, Mason, MilkSeller,
        Notable, Nurse, Pastor, Pensioner, Porter, PregnantWoman, QuarryWorker, RefuseCollector,
        StudentWoman, Supporter, Tailor, TeaPicker, Teacher, Welder, Wholesaler,
    };
    match who {
        Walker::Woman => &[
            Model::Neighbour(KabaWoman),
            Model::Neighbour(Hairdresser),
            Model::Neighbour(Teacher),
            Model::Neighbour(MilkSeller),
            Model::Neighbour(Nurse),
            Model::Neighbour(PregnantWoman),
            Model::Neighbour(StudentWoman),
            Model::Neighbour(TeaPicker),
            Model::Neighbour(Fishmonger),
            // `Walker::can_fall` counts by six, so this list has twelve.
            Model::Neighbour(KabaWoman),
            Model::Neighbour(Hairdresser),
            Model::Neighbour(Teacher),
        ],
        Walker::Man => &[
            Model::Neighbour(Mason),
            Model::Neighbour(Supporter),
            Model::Neighbour(Wholesaler),
            Model::Neighbour(Porter),
            Model::Neighbour(Pastor),
            Model::Neighbour(RefuseCollector),
            Model::Neighbour(Tailor),
            Model::Neighbour(Docker),
            Model::Neighbour(Welder),
            Model::Neighbour(Fisherman),
            Model::Neighbour(QuarryWorker),
            Model::Neighbour(CocoaFarmer),
        ],
        Walker::Elder => &[
            Model::Neighbour(Notable),
            Model::Neighbour(Pensioner),
            Model::Pedestrian(Pedestrian::OldWoman),
        ],
        Walker::Mother => &[Model::Neighbour(KabaWoman), Model::Pedestrian(Pedestrian::Mother)],
        Walker::Seller => &[
            Model::Neighbour(KabaWoman),
            Model::Pedestrian(Pedestrian::StreetSeller),
            Model::Neighbour(MilkSeller),
            Model::Neighbour(Porter),
            Model::Neighbour(Fishmonger),
        ],
        Walker::Pupil => &[Model::Pedestrian(Pedestrian::Schoolboy)],
        Walker::Child => {
            &[Model::Pedestrian(Pedestrian::DressGirl), Model::Pedestrian(Pedestrian::PrimaryPupil)]
        }
        Walker::Picker => &[Model::Neighbour(TeaPicker)],
    }
}

/// How many models of each cast this level draws.
fn kinds(level: Level) -> usize {
    match level {
        Level::Least | Level::Light => 1,
        Level::Medium => 2,
        Level::Strong | Level::Full => usize::MAX,
    }
}

fn model(level: Level, who: Walker, number: u8) -> Model {
    let cast = cast(who);
    cast[usize::from(number) % cast.len().min(kinds(level))]
}

/// What this one carries on their head. The light levels save it.
fn load(level: Level, who: Walker, model: Model, number: u8) -> Option<Load> {
    let Model::Neighbour(neighbour) = model else { return None };
    let has_one = neighbour.carries() && (who == Walker::Seller || number.is_multiple_of(3));
    let light = match level {
        Level::Least | Level::Light => return None,
        Level::Medium => "-light",
        Level::Strong | Level::Full => "",
    };
    let name = LOADS[usize::from(number / 3) % LOADS.len()];
    has_one.then(|| Load(format!("models/{name}{light}.glb")))
}

/// The file of what someone carries on their head.
#[derive(Component, Debug, Clone, PartialEq)]
struct Load(String);

fn dress(
    mut commands: Commands,
    choice: Option<Res<QualityChoice>>,
    new: Query<(Entity, &Townsperson), Added<Townsperson>>,
) {
    let level = crate::quality::now(choice);
    for (body, person) in &new {
        let (who, number) = (person.who, person.number);
        let model = model(level, who, number);
        let feet = Transform::from_xyz(0.0, -client::SIZE.y / 2.0, 0.0)
            .with_rotation(looking(person.towards) * model.ahead());
        // They have no plain shape that could stand in for them, so their model is always there.
        commands.entity(body).insert((Going::default(), DrawnNear(f32::MAX))).with_children(
            |body| {
                let mut shown = body.spawn((model, Variant { number, ..default() }, feet));
                // Nobody sits down with a basket on their head.
                let load = load(level, who, model, number).filter(|_| person.does != Does::Sits);
                if let Some(load) = load {
                    shown.insert(load);
                }
            },
        );
    }
}

type OfAPerson = (&'static Model, &'static ChildOf, &'static mut Transform);

fn look(
    time: Res<Time>,
    people: Query<&Townsperson, Without<Floored>>,
    mut models: Query<OfAPerson, Without<Townsperson>>,
) {
    let share = 1.0 - (-TURNS * time.delta_secs()).exp();
    for (model, body, mut place) in &mut models {
        let Ok(person) = people.get(body.parent()) else { continue };
        if person.towards != Vec2::ZERO {
            let turned = looking(person.towards) * model.ahead();
            place.rotation = place.rotation.slerp(turned, share);
        }
    }
}

/// Puts the load on the head of a model that just came. It goes away with the model.
fn load_up(
    mut commands: Commands,
    assets: Res<AssetServer>,
    shown: Query<(Entity, &Load), Added<Shown>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (model, load) in &shown {
        let mut parts = children.iter_descendants(model);
        let Some(top) = parts.find(|&part| names.get(part).is_ok_and(|it| it.as_str() == TOP))
        else {
            error!("a model has no bone {TOP}: its load stays away");
            continue;
        };
        commands.entity(top).with_child((
            Name::new(load.0.clone()),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(load.0.clone()))),
            Transform::from_xyz(0.0, -SINKS, 0.0),
        ));
    }
}

/// The arm that someone moves while they talk, and how far it is up, from 0 to 1.
#[derive(Component, Debug)]
struct Hand {
    upper: Entity,
    lower: Entity,
    /// 1 for the left arm, and -1 for the right one.
    side: f32,
    up: f32,
}

fn find_the_arms(
    mut commands: Commands,
    shown: Query<(Entity, &Model, &Variant, &ChildOf), Added<Shown>>,
    people: Query<(), With<Townsperson>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (model, kind, variant, body) in &shown {
        if !kind.has_free_hands() || !people.contains(body.parent()) {
            continue;
        }
        let is_left = variant.number.is_multiple_of(4);
        let [upper, lower] = if is_left {
            ["mixamorig:LeftArm", "mixamorig:LeftForeArm"]
        } else {
            ["mixamorig:RightArm", "mixamorig:RightForeArm"]
        };
        let bone = |wanted: &str| {
            let mut parts = children.iter_descendants(model);
            parts.find(|&part| names.get(part).is_ok_and(|name| name.as_str() == wanted))
        };
        if let (Some(upper), Some(lower)) = (bone(upper), bone(lower)) {
            let side = if is_left { 1.0 } else { -1.0 };
            commands.entity(model).try_insert(Hand { upper, lower, side, up: 0.0 });
        }
    }
}

/// Whether someone talks or shows what they want at this moment.
fn talks(person: &Townsperson, seconds: f32) -> bool {
    let has_a_word = match person.does {
        // Her hand goes from leaf to leaf.
        Does::Stands(HauntKind::Field, _) => return true,
        Does::Stands(HauntKind::Counter, _) => true,
        Does::Stands(HauntKind::Roadside, _) | Does::Sits => person.has_company,
        _ => false,
    };
    has_a_word && (seconds * TALKS.0 + f32::from(person.number)).sin() > TALKS.1
}

fn talk(
    time: Res<Time>,
    eyes: Query<&GlobalTransform, Eye>,
    people: Query<(&Townsperson, &GlobalTransform, &Going), Without<Floored>>,
    mut hands: Query<(Entity, &ChildOf, &InheritedVisibility, &mut Hand)>,
    parents: Query<&ChildOf>,
    mut places: Query<&mut Transform>,
) {
    let share = 1.0 - (-LIFTS * time.delta_secs()).exp();
    let seconds = time.elapsed_secs();
    for (model, body, visible, mut hand) in &mut hands {
        let Ok((person, at, going)) = people.get(body.parent()) else { continue };
        let wanted = if going.speed < 0.3 && talks(person, seconds) { 1.0 } else { 0.0 };
        if wanted == 0.0 && hand.up < 0.01 {
            continue;
        }
        hand.up += (wanted - hand.up) * share;
        let is_near =
            |eye: &GlobalTransform| eye.translation().distance(at.translation()) < SEES_HANDS;
        if !visible.get() || !eyes.iter().any(is_near) {
            continue;
        }
        let beat = (seconds * BEATS + f32::from(person.number)).sin();
        let picks = matches!(person.does, Does::Stands(HauntKind::Field, _));
        let lower = if picks { PICKS } else { LOWER } + Vec3::new(0.12 * beat, 0.3 * beat, 0.0);
        for (bone, way) in [(hand.upper, UPPER), (hand.lower, lower)] {
            let way = (way * Vec3::new(hand.side, 1.0, 1.0)).normalize();
            turn((model, bone), &parents, &mut places, |now| towards(now, way, hand.up));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_level_has_more_people_and_more_kinds() {
        let grows = |pair: &[Level]| {
            let ((few, near), (many, far)) = (crowd(pair[0]), crowd(pair[1]));
            few <= many && near <= far && kinds(pair[0]) <= kinds(pair[1])
        };
        assert!(Level::ALL.windows(2).all(grows));
    }

    #[test]
    fn nobody_looks_like_a_client_or_a_bandit() {
        let all = Walker::ALL.iter().flat_map(|who| cast(*who));
        for model in all {
            assert!(matches!(model, Model::Neighbour(_) | Model::Pedestrian(_)), "{model:?}");
        }
    }

    #[test]
    fn nobody_falls_who_looks_as_if_they_expect_a_child_or_carry_one() {
        let safe =
            [Model::Neighbour(Neighbour::PregnantWoman), Model::Pedestrian(Pedestrian::Mother)];
        for (level, who) in Level::ALL.into_iter().flat_map(|it| Walker::ALL.map(|who| (it, who))) {
            for number in 0..=u8::MAX {
                let is_safe = safe.contains(&model(level, who, number));
                assert!(!(is_safe && who.can_fall(number)), "{who:?} {number} on {level:?}");
            }
        }
    }

    #[test]
    fn everyone_of_the_town_is_in_a_cast() {
        for who in Neighbour::ALL {
            let model = Model::Neighbour(who);
            assert!(Walker::ALL.iter().any(|walker| cast(*walker).contains(&model)), "{who:?}");
        }
    }
}
