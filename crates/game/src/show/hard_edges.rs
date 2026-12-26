//! Lets things come and go at once on a graphics chip that cannot fade them.
//!
//! Without storage buffers, as with OpenGL on an old Pixel 10, Bevy 0.20.1 gives the table of the
//! distances the wrong size as soon as one thing fades. The drawing then fails, and the game stops.
//! Remove this once the game uses a Bevy release that sizes the table right (bevyengine/bevy#25687).

use std::ops::Range;

use bevy::{camera::visibility::VisibilityRange, prelude::*, render::renderer::RenderDevice};

/// With fewer storage buffers in a shader, Bevy keeps the distances in a table of a fixed size.
const STORAGE_BUFFERS_TO_FADE: u32 = 6;

/// Takes the fades away where the graphics chip cannot draw them.
pub struct HardEdgesPlugin;

impl Plugin for HardEdgesPlugin {
    fn build(&self, app: &mut App) {
        // After everything that gives a distance, and before the frame is drawn.
        app.add_systems(Last, sharpen.run_if(cannot_fade));
    }
}

fn cannot_fade(device: Option<Res<RenderDevice>>) -> bool {
    device.is_some_and(|device| {
        device.limits().max_storage_buffers_per_shader_stage < STORAGE_BUFFERS_TO_FADE
    })
}

fn sharpen(mut ranges: Query<&mut VisibilityRange, Changed<VisibilityRange>>) {
    for mut range in &mut ranges {
        if !range.is_abrupt() {
            range.start_margin = edge(&range.start_margin);
            range.end_margin = edge(&range.end_margin);
        }
    }
}

/// Two looks of one thing share a margin, so both must change at the same end of it. At the far end,
/// nothing goes sooner than with a fade.
fn edge(margin: &Range<f32>) -> Range<f32> {
    margin.end..margin.end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sharpened(range: VisibilityRange) -> VisibilityRange {
        let mut app = App::new();
        app.add_systems(Last, sharpen);
        let thing = app.world_mut().spawn(range).id();
        app.update();
        app.world().get::<VisibilityRange>(thing).expect("it keeps its distances").clone()
    }

    #[test]
    fn nothing_fades() {
        let near =
            VisibilityRange { start_margin: 0.0..0.0, end_margin: 17.0..20.0, use_aabb: true };
        let range = sharpened(near);
        assert!(range.is_abrupt());
        assert!(range.use_aabb);
    }

    #[test]
    fn one_look_starts_where_the_other_ends() {
        let near =
            VisibilityRange { start_margin: 0.0..0.0, end_margin: 17.0..20.0, use_aabb: false };
        let far =
            VisibilityRange { start_margin: 17.0..20.0, end_margin: 85.0..100.0, use_aabb: false };
        assert_eq!(sharpened(near).end_margin, sharpened(far).start_margin);
    }

    #[test]
    fn without_a_graphics_chip_nothing_changes() {
        let mut app = App::new();
        app.add_plugins(HardEdgesPlugin);
        let fades =
            VisibilityRange { start_margin: 0.0..0.0, end_margin: 17.0..20.0, use_aabb: false };
        let thing = app.world_mut().spawn(fades.clone()).id();
        app.update();
        assert!(app.world().get::<VisibilityRange>(thing) == Some(&fades));
    }
}
