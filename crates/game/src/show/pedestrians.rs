//! The people who cross the street: their models, how they move, and the things they hold.
//! The numbers come from `docs/reference/recipes.md` of `benskin-assets`.

use bevy::prelude::*;

use crate::{
    client::Passenger,
    quality::{self, QualityChoice},
    walking::{Model, Movement, Shown, Standing, WAIT},
};

/// Someone who crosses the street on foot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pedestrian {
    /// With her baby on her back and a shopping bag.
    Mother,
    /// With a flat box of small packets on his shoulder.
    StreetSeller,
    /// Under a black umbrella.
    OldWoman,
    /// She leads the line of pupils, with an arm up.
    Schoolgirl,
    /// In khaki.
    Schoolboy,
    /// The youngest pupil, in blue.
    PrimaryPupil,
    /// He runs after his football.
    FootballBoy,
    /// He rolls an old tyre with a stick.
    TyreBoy,
    /// In a yellow dress.
    DressGirl,
    /// He walks behind the zebus with a stick.
    Herder,
}

/// A thing that someone holds.
#[derive(Debug, Clone, Copy)]
struct Held {
    model: &'static str,
    /// The bone that carries it.
    bone: &'static str,
    /// Its place on this bone, in metres.
    place: Vec3,
    turn: Quat,
}

const LEFT_HAND: &str = "mixamorig:LeftHand";
const RIGHT_HAND: &str = "mixamorig:RightHand";

const SHOPPING_BAG: Held = Held {
    model: "prop-shopping-bag",
    bone: LEFT_HAND,
    place: Vec3::new(0.058, 0.532, 0.007),
    turn: Quat::from_xyzw(-0.883, 0.036, 0.467, 0.015),
};
const PACKET_BOX: Held = Held {
    model: "prop-packet-box",
    bone: LEFT_HAND,
    place: Vec3::new(0.018, 0.025, 0.026),
    turn: Quat::from_xyzw(0.538, 0.766, 0.336, 0.101),
};
const UMBRELLA: Held = Held {
    model: "prop-black-umbrella",
    bone: LEFT_HAND,
    place: Vec3::new(0.083, 0.068, -0.071),
    turn: Quat::from_xyzw(-0.356, 0.738, 0.569, 0.071),
};
const HERDER_STICK: Held = Held {
    model: "prop-herder-stick",
    bone: LEFT_HAND,
    place: Vec3::new(-0.086, 0.102, 0.148),
    turn: Quat::from_xyzw(-0.300, -0.813, -0.450, 0.215),
};
const HOOP_STICK: Held = Held {
    model: "prop-hoop-stick",
    bone: RIGHT_HAND,
    place: Vec3::new(-0.039, 0.267, 0.010),
    turn: Quat::from_xyzw(0.687, 0.719, 0.062, 0.086),
};

/// She makes a call on one phone, and holds the other.
const TWO_PHONES: [Held; 2] = [
    Held {
        model: "prop-phone",
        bone: RIGHT_HAND,
        place: Vec3::new(-0.044, 0.009, -0.004),
        turn: Quat::from_xyzw(0.086, -0.344, -0.226, 0.907),
    },
    Held {
        model: "prop-phone",
        bone: LEFT_HAND,
        place: Vec3::new(0.039, 0.037, -0.005),
        turn: Quat::from_xyzw(0.081, 0.367, 0.201, 0.905),
    },
];
const STICK_AND_RADIO: [Held; 2] = [
    Held {
        model: "prop-walking-stick",
        bone: RIGHT_HAND,
        place: Vec3::new(-0.621, 0.562, 0.550),
        turn: Quat::from_xyzw(-0.802, -0.216, -0.331, 0.447),
    },
    Held {
        model: "prop-radio",
        bone: LEFT_HAND,
        place: Vec3::new(0.035, 0.133, -0.005),
        turn: Quat::from_xyzw(0.099, -0.444, -0.700, 0.550),
    },
];

/// What a passenger holds while they wait with their hands before them. The light levels save it.
fn held_while_waiting(who: Passenger) -> &'static [Held] {
    match who {
        Passenger::Businesswoman => &TWO_PHONES,
        Passenger::Grandfather => &STICK_AND_RADIO,
        _ => &[],
    }
}

impl Pedestrian {
    /// Everyone.
    pub const ALL: [Self; 10] = [
        Self::Mother,
        Self::StreetSeller,
        Self::OldWoman,
        Self::Schoolgirl,
        Self::Schoolboy,
        Self::PrimaryPupil,
        Self::FootballBoy,
        Self::TyreBoy,
        Self::DressGirl,
        Self::Herder,
    ];

    /// The name of their model.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Mother => "crossing-mother",
            Self::StreetSeller => "crossing-street-seller",
            Self::OldWoman => "crossing-old-woman",
            Self::Schoolgirl => "crossing-schoolgirl",
            Self::Schoolboy => "crossing-schoolboy",
            Self::PrimaryPupil => "crossing-primary-pupil",
            Self::FootballBoy => "crossing-football-boy",
            Self::TyreBoy => "crossing-tyre-boy",
            Self::DressGirl => "crossing-dress-girl",
            Self::Herder => "crossing-herder",
        }
    }

    /// What they do while they wait.
    pub(crate) fn standing(self) -> &'static str {
        match self {
            Self::Schoolgirl => "stand_arm_up",
            _ if self.holds().is_some() => "stand_carry",
            _ => "stand",
        }
    }

    pub(crate) fn walking(self) -> Movement {
        match self {
            Self::Mother => ("walk_carry", 1.46),
            Self::StreetSeller => ("walk_carry", 1.39),
            Self::OldWoman => ("walk_carry", 1.34),
            Self::Herder => ("walk_carry", 1.38),
            Self::TyreBoy => ("walk_carry", 1.0),
            Self::Schoolgirl => ("walk_arm_up", 1.34),
            Self::Schoolboy => ("walk", 1.32),
            Self::PrimaryPupil => ("walk", 1.01),
            Self::FootballBoy => ("walk", 1.14),
            Self::DressGirl => ("walk", 1.11),
        }
    }

    /// Only those run who have a run that fits: a foot goes through a long skirt, and a hand that
    /// holds would let go.
    pub(crate) fn running(self) -> Option<Movement> {
        match self {
            Self::Schoolboy => Some(("run", 4.94)),
            Self::PrimaryPupil => Some(("run", 3.45)),
            Self::FootballBoy | Self::DressGirl => Some(("run", 3.92)),
            Self::TyreBoy => Some(("run_carry", 3.54)),
            _ => None,
        }
    }

    /// Whether they hold nothing, and no pose needs their arms.
    pub(crate) fn has_free_hands(self) -> bool {
        self.holds().is_none() && self != Self::Schoolgirl
    }

    /// Whether they can lift their right arm.
    pub(crate) fn has_a_free_hand(self) -> bool {
        self != Self::Schoolgirl && self.holds().is_none_or(|held| held.bone != RIGHT_HAND)
    }

    fn holds(self) -> Option<Held> {
        match self {
            Self::Mother => Some(SHOPPING_BAG),
            Self::StreetSeller => Some(PACKET_BOX),
            Self::OldWoman => Some(UMBRELLA),
            Self::Herder => Some(HERDER_STICK),
            Self::TyreBoy => Some(HOOP_STICK),
            _ => None,
        }
    }
}

type WhoHolds = (Entity, &'static Model, Option<&'static Standing>);

/// Puts the things in the hands of a model that just came. They go away with the model.
pub(crate) fn hand_over(
    mut commands: Commands,
    assets: Res<AssetServer>,
    choice: Option<Res<QualityChoice>>,
    shown: Query<WhoHolds, Added<Shown>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    let level = quality::now(choice);
    let is_light = level.is_light();
    let held = |model: &Model, standing: Option<&Standing>| match *model {
        Model::Pedestrian(who) => who.holds().into_iter().collect(),
        Model::Passenger(who) if !is_light && standing.is_some_and(|it| it.0 == WAIT) => {
            held_while_waiting(who).to_vec()
        }
        _ => Vec::new(),
    };
    let all = shown.iter().flat_map(|(entity, model, standing)| {
        held(model, standing).into_iter().map(move |held| (entity, model, held))
    });
    for (entity, model, held) in all {
        let hand = children
            .iter_descendants(entity)
            .find(|&part| names.get(part).is_ok_and(|name| name.as_str() == held.bone));
        let Some(hand) = hand else {
            error!("{} has no bone {}: the hands stay empty", model.name(), held.bone);
            continue;
        };
        let is_carried_along = matches!(model, Model::Pedestrian(_));
        let light = if is_carried_along && level <= benskin_sim::quality::Level::Medium {
            "-light"
        } else {
            ""
        };
        let file = format!("models/{}{light}.glb", held.model);
        commands.entity(hand).with_child((
            Name::new(file.clone()),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(file))),
            Transform::from_translation(held.place).with_rotation(held.turn.normalize()),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_holds_a_thing_never_lets_go_of_it() {
        for who in Pedestrian::ALL.into_iter().filter(|who| who.holds().is_some()) {
            let moves = [who.standing(), who.walking().0];
            let all = moves.into_iter().chain(who.running().map(|run| run.0));
            for name in all {
                assert!(name.ends_with("_carry"), "{who:?} opens the hand in {name}");
            }
        }
    }

    #[test]
    fn the_things_of_waiting_passengers_have_their_files() {
        for who in [Passenger::Businesswoman, Passenger::Grandfather] {
            let things = held_while_waiting(who);
            assert_eq!(things.len(), 2, "{who:?}");
            for held in things {
                let file =
                    format!("{}/assets/models/{}.glb", env!("CARGO_MANIFEST_DIR"), held.model);
                assert!(std::path::Path::new(&file).exists(), "{file}");
            }
        }
    }
}
