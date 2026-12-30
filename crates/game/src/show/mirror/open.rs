//! Which river, lake or sea the picture in the water is for.

use benskin_sim::water::LEVEL;
use bevy::prelude::*;

use crate::river_level::RiverLevel;

/// How far ahead of the camera to look for open water, in metres.
const AHEAD: [f32; 4] = [4.0, 9.0, 15.0, 22.0];
/// A graphics card also looks further and to both sides, by these angles. The mirror then does not come and go
/// while the player rides along the bank.
const FAR_AHEAD: [f32; 6] = [4.0, 9.0, 15.0, 22.0, 34.0, 50.0];
const ASIDE: [f32; 5] = [0.0, -0.35, 0.35, -0.7, 0.7];
/// The mirror follows a river that rises in steps of so many metres.
const RISES_BY: f32 = 0.02;

/// Open water that the camera looks at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Ahead {
    pub(super) level: f32,
    pub(super) is_lake: bool,
}

/// The nearest open water in front of the camera that is a level mirror.
pub(super) fn open_water(
    camera: &Transform,
    rivers: &RiverLevel,
    looks_far: bool,
) -> Option<Ahead> {
    let waters = rivers.waters()?;
    let (from, ahead) = (camera.translation.xz(), camera.forward().xz().normalize_or_zero());
    let (steps, sides) =
        if looks_far { (&FAR_AHEAD[..], &ASIDE[..]) } else { (&AHEAD[..], &ASIDE[..1]) };
    let mut places = steps.iter().flat_map(|metres| {
        sides.iter().map(move |side| from + Vec2::from_angle(*side).rotate(ahead) * *metres)
    });
    let at = places.find(|&at| rivers.depth(at) > 0.0)?;
    let is_lake = waters.out_on_the_lake(at.x, at.y) > 0.0;
    if !is_lake && rivers.runs_down(at) {
        return None;
    }
    // It rises in small steps, because each new height costs an upload.
    let level = LEVEL + ((rivers.surface(at) - LEVEL) / RISES_BY).round() * RISES_BY;
    (camera.translation.y > level).then_some(Ahead { level, is_lake })
}

#[cfg(test)]
mod tests {
    use benskin_sim::{map::Map, region::Region, relief::Relief};
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::ground::{Shape, Town};

    /// What a camera at the first place sees that looks at the second one.
    fn seen(region: Region, from: Vec2, to: Vec2, looks_far: bool) -> Option<Ahead> {
        let map = Map::of(region, 1);
        let mut world = World::new();
        world.insert_resource(Shape(Relief::of(&map)));
        world.insert_resource(Town(map));
        let camera = Transform::from_xyz(from.x, 4.0, from.y)
            .looking_at(Vec3::new(to.x, 1.0, to.y), Vec3::Y);
        world
            .run_system_once(move |rivers: RiverLevel| open_water(&camera, &rivers, looks_far))
            .unwrap()
    }

    #[test]
    fn who_rides_along_a_lake_sees_its_mirror_only_where_the_level_pays_for_it() {
        // On the west bank of the tongue of land.
        let (from, shore) = (Vec2::new(-41.7, 36.4), Vec2::new(-95.0, 47.9));
        let lake = Some(Ahead { level: LEVEL, is_lake: true });
        assert_eq!(seen(Region::LakeTown, from, shore, false), lake);
        let along = from + (shore - from).rotate(Vec2::from_angle(1.5));
        assert_eq!(seen(Region::LakeTown, from, along, false), None);
        assert_eq!(seen(Region::LakeTown, from, along, true), lake);
    }

    #[test]
    fn a_river_is_no_lake() {
        let waters = Map::of(Region::LargeTown, 1).waters;
        let river = &waters.rivers[0];
        let at = Vec2::from(river.points()[river.points().len() / 2]);
        let seen = seen(Region::LargeTown, at - Vec2::X * 9.0, at, false);
        assert_eq!(seen.map(|it| it.is_lake), Some(false));
    }
}
