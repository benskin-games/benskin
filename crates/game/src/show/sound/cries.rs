//! Who cries out when something frightens them: animals who run away, and people who see a hard crash.

use benskin_sim::noise::{Alert, Blow, Hearer, Reaction, Source};
use bevy::prelude::*;

use super::{Heard, Sound};
use crate::{
    bike::Bike,
    noise::{self, Clash, Hears},
};

/// The same kind of animal does not cry again so soon, and neither do people gasp, in seconds.
const BREATH: f32 = 3.5;
/// People gasp this long after a crash at the latest, in seconds.
const GASPS_WITHIN: f32 = 1.0;
/// A single person does not sound like the many in the file.
const MANY: usize = 2;
/// The kinds of animals that have a voice.
const VOICES: [Sound; 4] =
    [Sound::GoatFright, Sound::HensFright, Sound::ZebuFright, Sound::PigFright];

pub(super) struct CriesPlugin;

impl Plugin for CriesPlugin {
    fn build(&self, app: &mut App) {
        // A reaction begins in one fixed step, so a system of the picture could miss it.
        app.add_message::<Clash>()
            .add_message::<Heard>()
            .add_systems(FixedUpdate, (cry, gasp).after(noise::listen));
    }
}

/// The voice of an animal. A dog barks by itself, and there is no file for the others.
fn voice(hearer: Hearer) -> Option<Sound> {
    match hearer {
        Hearer::Goat => Some(Sound::GoatFright),
        Hearer::Fowl => Some(Sound::HensFright),
        Hearer::Zebu => Some(Sound::ZebuFright),
        Hearer::Pig => Some(Sound::PigFright),
        _ => None,
    }
}

/// An animal cries as it starts to run. In a herd, the player hears the nearest one.
fn cry(
    time: Res<Time>,
    bike: Option<Single<&Transform, With<Bike>>>,
    animals: Query<(&Hears, &GlobalTransform)>,
    mut breath: Local<[f32; VOICES.len()]>,
    mut heard: MessageWriter<Heard>,
) {
    let seconds = time.delta_secs();
    breath.iter_mut().for_each(|left| *left -= seconds);
    let Some(bike) = bike else { return };
    let flees = |hears: &Hears| {
        hears.0.begins(seconds).is_some_and(|alert| alert.reaction == Reaction::Flees)
    };
    let frightened: Vec<(Sound, Vec3)> = animals
        .iter()
        .filter(|(hears, _)| flees(hears))
        .filter_map(|(hears, place)| Some((voice(hears.0.hearer())?, place.translation())))
        .collect();
    let far = |place: &Vec3| place.distance(bike.translation);
    for (sound, breath) in VOICES.into_iter().zip(&mut *breath) {
        let same = frightened.iter().filter(|it| it.0 == sound).map(|it| it.1);
        let nearest = same.min_by(|one, other| far(one).total_cmp(&far(other)));
        if let Some(place) = nearest.filter(|_| *breath <= 0.0) {
            *breath = BREATH;
            heard.write(Heard::from(sound, place));
        }
    }
}

/// Whether this one reacts to a crash, more than with a look.
fn is_shocked(alert: &Alert) -> bool {
    alert.source == Source::Crash && alert.reaction >= Reaction::Starts
}

/// People gasp together once at least two of them have understood a hard crash.
fn gasp(
    time: Res<Time>,
    mut clashes: MessageReader<Clash>,
    people: Query<(&Hears, &GlobalTransform)>,
    (mut shock, mut breath): (Local<f32>, Local<f32>),
    mut heard: MessageWriter<Heard>,
) {
    *shock -= time.delta_secs();
    *breath -= time.delta_secs();
    if clashes.read().filter(|clash| clash.crash().blow() >= Blow::Crunch).count() > 0 {
        *shock = GASPS_WITHIN;
    }
    if *shock <= 0.0 || *breath > 0.0 {
        return;
    }
    let shocked: Vec<Vec3> = people
        .iter()
        .filter(|(hears, _)| matches!(hears.0.hearer(), Hearer::Person | Hearer::Child))
        .filter(|(hears, _)| hears.0.alert().is_some_and(|alert| is_shocked(&alert)))
        .map(|(_, place)| place.translation())
        .collect();
    if shocked.len() >= MANY {
        (*shock, *breath) = (0.0, BREATH);
        let middle = shocked.iter().sum::<Vec3>() / shocked.len() as f32;
        heard.write(Heard::from(Sound::PeopleGasp, middle));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::crash::Obstacle;
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[derive(Resource, Default)]
    struct Sounds(Vec<Sound>);

    /// A street where these stand 5 m from the bike.
    fn street(who: &[Hearer]) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, CriesPlugin))
            .add_message::<noise::Noise>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
            .init_resource::<Sounds>()
            .add_systems(FixedUpdate, noise::listen)
            .add_systems(Update, |mut heard: MessageReader<Heard>, mut all: ResMut<Sounds>| {
                all.0.extend(heard.read().map(|heard| heard.sound));
            });
        app.world_mut().spawn((Bike, Transform::default()));
        for (number, &who) in (0..).zip(who) {
            app.world_mut()
                .spawn((Hears::new(who, number), GlobalTransform::from_xyz(5.0, 0.0, 0.0)));
        }
        app.update();
        app
    }

    fn after_a_crash(who: &[Hearer], closing: f32) -> Vec<Sound> {
        let mut app = street(who);
        let (one, other) = (Obstacle::Bike, Obstacle::Vehicle);
        app.world_mut().write_message(Clash { at: Vec3::ZERO, one, other, closing });
        (0..64).for_each(|_| app.update());
        std::mem::take(&mut app.world_mut().resource_mut::<Sounds>().0)
    }

    #[test]
    fn each_kind_of_animal_cries_once() {
        let who =
            [Hearer::Goat, Hearer::Goat, Hearer::Fowl, Hearer::Zebu, Hearer::Pig, Hearer::Cat];
        let mut cries = after_a_crash(&who, 14.0);
        cries.sort_by_key(|sound| *sound as usize);
        assert_eq!(cries, VOICES);
    }

    #[test]
    fn people_gasp_only_together_and_only_after_a_hard_crash() {
        assert_eq!(after_a_crash(&[Hearer::Person; 3], 14.0), [Sound::PeopleGasp]);
        assert_eq!(after_a_crash(&[Hearer::Person], 14.0), []);
        assert_eq!(after_a_crash(&[Hearer::Person; 3], 3.0), []);
    }
}
