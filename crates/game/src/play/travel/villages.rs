//! Notices when the player rides into a village beside a road. It is no map of its own, so no gate tells.

use benskin_sim::region::{Region, RoadVillage};
use bevy::prelude::*;

use super::Ridden;
use crate::ground::Town;

/// How far outside a village the bike has to be before a ride back into it counts, in metres. Else, who
/// rides along its edge would come in again and again.
const OUTSIDE: f32 = 30.0;

/// The player rode into this village. A game that opens there sends none, as with
/// [`CameTo`](super::CameTo).
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct RodeInto(pub RoadVillage);

pub(super) fn plugin(app: &mut App) {
    app.add_message::<RodeInto>().add_systems(Update, notice);
}

/// The village where the bike is after it was in `last`.
fn now_in(region: Region, last: Option<RoadVillage>, at: Vec2) -> Option<RoadVillage> {
    let stays = last.filter(|it| it.area.distance(at.x, at.y) < OUTSIDE);
    stays.or_else(|| region.villages().iter().find(|it| it.area.contains(at.x, at.y)).copied())
}

fn notice(
    town: Res<Town>,
    bike: Option<Single<&Transform, Ridden>>,
    mut last: Local<Option<RoadVillage>>,
    mut rode: MessageWriter<RodeInto>,
    mut is_new: Local<bool>,
) {
    *is_new |= town.is_changed();
    let Some(bike) = bike else { return };
    // On a new map, or on the next day, the bike may already stand in a village.
    let is_new = std::mem::take(&mut *is_new);
    let before = if is_new { None } else { *last };
    let now = now_in(town.0.region, before, bike.translation.xz());
    if let Some(village) = now
        && before != now
        && !is_new
    {
        rode.write(RodeInto(village));
    }
    *last = now;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bike::Bike, bike_motion::OnStand};

    /// Which villages the player rode into on the first road, on the way along these places.
    fn on_the_way(places: &[(f32, f32)], stands: bool) -> Vec<&'static str> {
        #[derive(Resource, Default)]
        struct Told(Vec<&'static str>);
        let mut app = App::new();
        app.add_plugins(plugin).init_resource::<Told>().add_systems(
            Last,
            |mut rode: MessageReader<RodeInto>, mut told: ResMut<Told>| {
                told.0.extend(rode.read().map(|it| it.0.name));
            },
        );
        app.insert_resource(Town(benskin_sim::map::Map::of(Region::FirstRoad, 21)));
        let bike = app.world_mut().spawn((Bike, Transform::default())).id();
        if stands {
            app.world_mut().entity_mut(bike).insert(OnStand);
        }
        for (x, z) in places {
            app.world_mut().entity_mut(bike).insert(Transform::from_xyz(*x, 0.0, *z));
            app.update();
        }
        app.world().resource::<Told>().0.clone()
    }

    const BEFORE: (f32, f32) = (-740.0, 810.0);
    const IN_THE_FIRST: (f32, f32) = (-470.0, 775.0);

    #[test]
    fn each_village_on_the_way_tells_its_name_once() {
        let way = [BEFORE, IN_THE_FIRST, (-380.0, 800.0), (0.0, 790.0), (690.0, 560.0)];
        assert_eq!(on_the_way(&way, false), ["Small Stop", "Demi-Tour"]);
    }

    #[test]
    fn only_a_rider_who_was_really_outside_comes_in_again() {
        let edge = [BEFORE, (-580.0, 760.0), (-600.0, 760.0), (-580.0, 760.0)];
        assert_eq!(on_the_way(&edge, false).len(), 1);
        let back = [BEFORE, IN_THE_FIRST, BEFORE, IN_THE_FIRST];
        assert_eq!(on_the_way(&back, false).len(), 2);
    }

    #[test]
    fn a_game_that_opens_in_a_village_and_a_bike_on_its_stand_tell_nothing() {
        assert!(on_the_way(&[IN_THE_FIRST, (-460.0, 775.0)], false).is_empty());
        assert!(on_the_way(&[BEFORE, IN_THE_FIRST], true).is_empty());
    }
}
