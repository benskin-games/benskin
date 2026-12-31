//! A closed page costs nothing.
//!
//! The engine lays out every part of the interface in each frame, also the hidden ones: the pages of the
//! settings alone have hundreds. So a part of the interface that nobody sees hangs on something that is not
//! a part of the interface. The engine only starts from what hangs on nothing, and passes it over.

use bevy::{camera::visibility::VisibilitySystems, prelude::*, ui::UiSystems};

/// A page sleeps once it was hidden for this many frames, so that one that blinks stays awake.
const FALLS_ASLEEP_AFTER: u32 = 60;

/// What every sleeping page hangs on.
#[derive(Component)]
struct Bed;

/// This page sleeps.
#[derive(Component)]
struct Asleep;

/// Lets the hidden parts of the interface sleep.
pub struct AsleepPlugin;

impl Plugin for AsleepPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Bed, Name::new("Closed pages"), Visibility::Hidden));
        })
        .add_systems(
            PostUpdate,
            (wake_up, fall_asleep)
                .chain()
                .before(UiSystems::Prepare)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

/// Brings a page back in the frame in which it opens.
fn wake_up(
    mut commands: Commands,
    pages: Query<(Entity, &Visibility), With<Asleep>>,
    mut children: Query<&mut Children>,
    mut texts: Query<&mut Text>,
) {
    for (page, _) in pages.iter().filter(|(_, look)| **look != Visibility::Hidden) {
        commands.entity(page).remove::<(Asleep, ChildOf)>();
        // What came or went meanwhile is news for the layout.
        let parts: Vec<_> =
            std::iter::once(page).chain(children.as_readonly().iter_descendants(page)).collect();
        for part in parts {
            if let Ok(mut children) = children.get_mut(part) {
                children.set_changed();
            }
            // The engine does not measure a text that changes while its page sleeps.
            if let Ok(mut text) = texts.get_mut(part) {
                text.set_changed();
            }
        }
    }
}

type Awake = (With<Node>, Without<ChildOf>);

fn fall_asleep(
    mut commands: Commands,
    bed: Option<Single<Entity, With<Bed>>>,
    pages: Query<(Entity, &Visibility, &Children), Awake>,
    mut hidden: Local<bevy::ecs::entity::EntityHashMap<u32>>,
) {
    let Some(bed) = bed else { return };
    hidden.retain(|page, _| pages.get(*page).is_ok_and(|it| it.1 == Visibility::Hidden));
    for (page, ..) in pages.iter().filter(|it| it.1 == Visibility::Hidden) {
        let frames = hidden.entry(page).or_default();
        *frames += 1;
        if *frames > FALLS_ASLEEP_AFTER {
            commands.entity(page).insert((Asleep, ChildOf(*bed)));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::{
        asset::AssetPlugin, input::InputPlugin, text::TextPlugin, ui::UiPlugin,
        window::WindowPlugin,
    };

    use super::*;

    fn wait(app: &mut App) {
        for _ in 0..FALLS_ASLEEP_AFTER + 2 {
            app.update();
        }
    }

    fn show(app: &mut App, page: Entity, look: Visibility) {
        *app.world_mut().get_mut::<Visibility>(page).unwrap() = look;
    }

    /// The interface with one closed page, which has one part.
    fn closed_page() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            WindowPlugin::default(),
            InputPlugin,
            bevy::image::ImagePlugin::default(),
            bevy::image::TextureAtlasPlugin,
            TextPlugin,
            UiPlugin,
            AsleepPlugin,
        ));
        app.world_mut().spawn(Camera2d);
        let page = Node { width: px(100), height: px(100), ..default() };
        let page = app.world_mut().spawn((page, Visibility::Hidden)).id();
        let part = Node { width: percent(50), height: px(10), ..default() };
        let part = app.world_mut().spawn((part, ChildOf(page))).id();
        wait(&mut app);
        (app, page, part)
    }

    #[test]
    fn a_page_sleeps_while_it_is_closed_and_no_longer() {
        let (mut app, page, _) = closed_page();
        assert!(app.world().entity(page).contains::<ChildOf>());
        show(&mut app, page, Visibility::Inherited);
        app.update();
        assert!(!app.world().entity(page).contains::<ChildOf>());
        wait(&mut app);
        assert!(!app.world().entity(page).contains::<ChildOf>());
    }

    #[test]
    fn a_part_that_came_while_the_page_slept_is_there_when_it_opens() {
        let (mut app, page, part) = closed_page();
        let new = Node { width: percent(20), height: px(10), ..default() };
        let new = app.world_mut().spawn((new, ChildOf(page))).id();
        app.world_mut().despawn(part);
        wait(&mut app);
        show(&mut app, page, Visibility::Inherited);
        app.update();
        app.update();
        assert!(app.world().get::<ComputedNode>(new).unwrap().size.y > 0.0);
    }

    #[test]
    fn a_text_that_changed_while_the_page_slept_has_its_size_when_it_opens() {
        let (mut app, page, _) = closed_page();
        let text =
            app.world_mut().spawn((Text::default(), TextLayout::no_wrap(), ChildOf(page))).id();
        // The page was open once, and closed again.
        for look in [Visibility::Inherited, Visibility::Hidden] {
            show(&mut app, page, look);
            wait(&mut app);
        }
        app.world_mut().get_mut::<Text>(text).unwrap().0 = "Big Wata".into();
        app.update();
        show(&mut app, page, Visibility::Inherited);
        app.update();
        app.update();
        assert!(app.world().get::<ComputedNode>(text).unwrap().size.x > 0.0);
    }
}
