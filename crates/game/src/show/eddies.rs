//! What is special about the water near the camera: it turns behind the posts of the nearest bridge and
//! where a brook joins a larger river, and a river stays brown far out in the sea. `eddies.wesl` draws it, so it costs no draw call.

use benskin_sim::water::{Bridge, Meeting, Mouth, RISES, Waters};
use bevy::{prelude::*, render::render_resource::ShaderType};

use crate::{
    ground::Town,
    mirror::Eye,
    open_water::{OpenWater, Rivers},
    river_level::RiverLevel,
    town_look::BridgeLook,
};

/// The most posts of a bridge. `eddies.wesl` has it too.
pub(crate) const POSTS: usize = 16;
/// The most mouths of rivers. `eddies.wesl` has it too.
const MOUTHS: usize = 2;
/// The brown water in the sea shows from as far as this, in metres.
const MOUTH_SEEN: f32 = 900.0;
/// Further from the camera than this, nobody sees the water turn, in metres. `DETAIL_SEEN` in
/// `open_water.wesl` is the same.
const SEEN: f32 = 60.0;

/// What the shader needs to know. The browser needs groups of four numbers.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Eddies {
    /// The middle of the nearest bridge along x and z, how far its posts are from there, and how many
    /// there are: 0 when none is close.
    bridge: Vec4,
    /// The nearest place where a river joins another one, along x and z, how far down the larger river
    /// it is, and on which side: 1 for the right, -1 for the left, 0 when none is close.
    meeting: Vec4,
    /// Each post along x and z, and half its width.
    posts: [Vec4; POSTS],
    /// How high the rivers have risen, in metres, how many seconds of flow the flood has added, and how
    /// much faster than usual they are now.
    flood: Vec4,
    /// The nearest mouths along x and z, and half the width of the river there: 0 for none.
    mouths: [Vec4; MOUTHS],
}

/// In a flood, the water is this much faster, as a share of its usual speed.
const FASTER: f32 = 0.8;
/// A smaller change of the level is not seen, and costs an upload.
const SMALLEST_RISE: f32 = 0.002;

/// Where rivers end: in each other, and in the sea.
#[derive(Default)]
struct Ends {
    meetings: Vec<Meeting>,
    mouths: Vec<Mouth>,
}

impl Eddies {
    /// What turns the water near this place.
    fn near(waters: &Waters, ends: &Ends, (x, z): (f32, f32)) -> Self {
        let away = |at: (f32, f32)| (at.0 - x).hypot(at.1 - z);
        let mut eddies = Self::default();
        let bridges = waters.bridges.iter().filter(|it| away(it.at) < SEEN + it.half_length);
        if let Some(bridge) = bridges.min_by(|one, other| away(one.at).total_cmp(&away(other.at))) {
            let posts = posts(bridge);
            for (place, post) in eddies.posts.iter_mut().zip(&posts) {
                *place = *post;
            }
            let (x, z) = bridge.at;
            let reach = bridge.half_length.hypot(bridge.half_width);
            eddies.bridge = Vec4::new(x, z, reach, posts.len().min(POSTS) as f32);
        }
        let meetings = ends.meetings.iter().filter(|it| away(it.at) < 2.0 * SEEN);
        if let Some(it) = meetings.min_by(|one, other| away(one.at).total_cmp(&away(other.at))) {
            let side = if it.is_on_the_right { 1.0 } else { -1.0 };
            eddies.meeting = Vec4::new(it.at.0, it.at.1, it.along, side);
        }
        let mut mouths: Vec<_> = ends.mouths.iter().filter(|it| away(it.at) < MOUTH_SEEN).collect();
        mouths.sort_by(|one, other| away(one.at).total_cmp(&away(other.at)));
        for (place, it) in eddies.mouths.iter_mut().zip(mouths) {
            *place = Vec4::new(it.at.0, it.at.1, it.half_width, 0.0);
        }
        eddies
    }
}

/// The posts of a bridge that stand in its river.
fn posts(bridge: &Bridge) -> Vec<Vec4> {
    let look = BridgeLook::of(bridge);
    let (along, across, half) = look.posts();
    let longer = look.stretched(bridge).x;
    let place = |along: f32, across: f32| {
        let (x, z) = bridge.point(along * longer, across);
        Vec4::new(x, z, half, 0.0)
    };
    along.iter().flat_map(|&along| across.iter().map(move |&across| place(along, across))).collect()
}

/// Tells the water which posts are near the camera.
fn follow_the_camera(
    (time, town, level): (Res<Time>, Res<Town>, RiverLevel),
    rivers: Res<Rivers>,
    eye: Query<&Transform, Eye>,
    (mut ends, mut added): (Local<Ends>, Local<f32>),
    mut open: ResMut<Assets<OpenWater>>,
) {
    let waters = &town.0.waters;
    if town.is_changed() {
        *ends = Ends { meetings: waters.meetings(), mouths: waters.mouths() };
    }
    let Ok(eye) = eye.single() else { return };
    let flood = level.flood();
    // The shader has one clock. A river that got faster on it would jump, so the seconds of a flood
    // add up here.
    *added += FASTER * flood * time.delta_secs();
    let risen = (RISES * flood / SMALLEST_RISE).round() * SMALLEST_RISE;
    let eddies = Eddies {
        flood: Vec4::new(risen, *added, FASTER * flood, flood),
        ..Eddies::near(waters, &ends, (eye.translation.x, eye.translation.z))
    };
    if open.get(&rivers.0).is_some_and(|water| water.extension.eddies != eddies)
        && let Some(mut water) = open.get_mut(&rivers.0)
    {
        water.extension.eddies = eddies;
    }
}

/// Lets the water turn behind what stands in it.
pub(crate) struct EddiesPlugin;

impl Plugin for EddiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, follow_the_camera.run_if(resource_exists::<Town>));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street;

    #[test]
    fn the_posts_of_each_bridge_stand_under_it() {
        let waters = &street::map().waters;
        for bridge in &waters.bridges {
            let posts = posts(bridge);
            assert!(posts.len() <= POSTS, "{} posts", posts.len());
            for post in posts {
                assert_eq!(waters.bridge_at(post.x, post.y), Some(bridge), "{post}");
            }
        }
    }

    #[test]
    fn only_a_bridge_that_is_near_turns_the_water() {
        let waters = &street::map().waters;
        let bridge = waters.bridges.iter().find(|it| !posts(it).is_empty()).unwrap();
        let near = Eddies::near(waters, &Ends::default(), bridge.at);
        assert_eq!(near.bridge.xy(), Vec2::from(bridge.at));
        assert!(near.bridge.w > 0.0);
        let ends = Ends { meetings: waters.meetings(), mouths: waters.mouths() };
        assert_eq!(Eddies::near(waters, &ends, (9e4, 9e4)), Eddies::default());
    }
}
