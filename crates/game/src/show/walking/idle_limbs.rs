//! The bones of whoever nobody sees forget who moves them.
//!
//! On the best level, everyone of the map has their skeleton. Bevy would ask each of some 27,000 bones in every
//! frame whether a movement plays, though nearly nobody of them is in the picture.

use bevy::{animation::AnimatedBy, prelude::*};

use super::Shown;

/// Many only go behind a post, and it takes time to change all bones of someone. So nothing changes before
/// they were unseen for this long, in seconds.
const FORGETS: f32 = 3.0;

/// How long nobody saw someone, and which bones forgot who moves them.
#[derive(Default)]
pub(super) struct Idle {
    unseen: f32,
    limbs: Vec<Entity>,
}

/// It runs after `step`, which says who rests.
pub(super) fn forget(
    mut commands: Commands,
    time: Res<Time>,
    mut people: Query<&mut Shown>,
    children: Query<&Children>,
    moved: Query<&AnimatedBy>,
) {
    for mut shown in &mut people {
        let Some(player) = shown.player else { continue };
        // Nothing listens for a change of `Shown` here.
        let rests = shown.rests;
        let idle = &mut shown.bypass_change_detection().idle;
        if !rests {
            idle.unseen = 0.0;
            for limb in idle.limbs.drain(..) {
                commands.entity(limb).try_insert(AnimatedBy(player));
            }
            continue;
        }
        let is_new = idle.unseen < FORGETS;
        idle.unseen += time.delta_secs();
        if is_new && idle.unseen >= FORGETS {
            // What someone holds or carries may have a player of its own.
            let is_its_own = |&part: &Entity| moved.get(part).is_ok_and(|it| it.0 == player);
            let all = std::iter::once(player).chain(children.iter_descendants(player));
            idle.limbs = all.filter(is_its_own).collect();
            for &limb in &idle.limbs {
                commands.entity(limb).try_remove::<AnimatedBy>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn bones_forget_after_a_while_and_know_again_at_once_but_what_is_held_keeps_its_own() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, forget);
        let world = app.world_mut();
        let [player, other] = [(); 2].map(|()| world.spawn_empty().id());
        let hand = world.spawn((ChildOf(player), AnimatedBy(player))).id();
        let held = world.spawn((ChildOf(hand), AnimatedBy(other))).id();
        let person = world.spawn(Shown { player: Some(player), ..default() }).id();
        let mut moved_after = |rests: bool, seconds: f32| {
            let world = app.world_mut();
            world.get_mut::<Shown>(person).unwrap().rests = rests;
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(seconds));
            app.update();
            [hand, held].map(|it| app.world().get::<AnimatedBy>(it).map(|it| it.0))
        };
        let all = [Some(player), Some(other)];
        assert_eq!(moved_after(false, 5.0), all);
        assert_eq!(moved_after(true, 1.0), all, "it is only behind a post");
        assert_eq!(moved_after(true, 2.5), [None, Some(other)]);
        assert_eq!(moved_after(true, 2.5), [None, Some(other)]);
        assert_eq!(moved_after(false, 0.01), all);
    }
}
