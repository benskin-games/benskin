//! Where the water of a river turns: behind the posts of the nearest bridge, and where a brook joins a
//! larger river. `eddies.wesl` draws it, so it costs no draw call.

use benskin_sim::water::{Bridge, Meeting, Waters};
use bevy::{prelude::*, render::render_resource::ShaderType};

use crate::{
    ground::Town,
    mirror::Eye,
    open_water::{OpenWater, Rivers},
    town_look::BridgeLook,
};

/// The most posts of a bridge. `eddies.wesl` has it too.
pub(crate) const POSTS: usize = 16;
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
}

impl Eddies {
    /// What turns the water near this place.
    fn near(waters: &Waters, meetings: &[Meeting], (x, z): (f32, f32)) -> Self {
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
        let meetings = meetings.iter().filter(|it| away(it.at) < 2.0 * SEEN);
        if let Some(it) = meetings.min_by(|one, other| away(one.at).total_cmp(&away(other.at))) {
            let side = if it.is_on_the_right { 1.0 } else { -1.0 };
            eddies.meeting = Vec4::new(it.at.0, it.at.1, it.along, side);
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
    town: Res<Town>,
    rivers: Res<Rivers>,
    eye: Query<&Transform, Eye>,
    mut meetings: Local<Vec<Meeting>>,
    mut open: ResMut<Assets<OpenWater>>,
) {
    let waters = &town.0.waters;
    if town.is_changed() {
        *meetings = waters.meetings();
    }
    let Ok(eye) = eye.single() else { return };
    let eddies = Eddies::near(waters, &meetings, (eye.translation.x, eye.translation.z));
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
        let near = Eddies::near(waters, &[], bridge.at);
        assert_eq!(near.bridge.xy(), Vec2::from(bridge.at));
        assert!(near.bridge.w > 0.0);
        assert_eq!(Eddies::near(waters, &waters.meetings(), (9e4, 9e4)), Eddies::default());
    }
}
