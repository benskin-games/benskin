//! Nobody pays for a street that nobody sees.
//!
//! The pages of a start cover the whole screen, and the town comes behind them. Once it is there, the
//! cameras look at nothing until the ride begins, so that a phone stays cool and the page stays smooth.

use bevy::{
    camera::visibility::{RenderLayers, VisibilitySystems},
    prelude::*,
};

use crate::{
    mirror::{Eye, Small, seen_by_the_player},
    settings_page::Page,
    town_view::Veil,
};

pub(crate) struct HiddenStreetPlugin;

impl Plugin for HiddenStreetPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            rest.run_if(resource_exists::<Page>).before(VisibilitySystems::CheckVisibility),
        );
    }
}

/// The camera of the player goes on, because it also paints the page. It only sees nothing.
fn rest(
    page: Res<Page>,
    veil: Option<Res<Veil>>,
    mut rests: Local<bool>,
    mut eye: Query<&mut RenderLayers, Eye>,
    mut small: Query<&mut Camera, Small>,
) {
    // Behind the page, the street is drawn until it is there. So the graphics chip knows it already
    // when the ride begins.
    let is_there = veil.is_none_or(|veil| !veil.is_closed() && veil.darkness() == 0.0);
    let hidden = page.asks_first() && is_there;
    if *rests != hidden {
        let layers = if hidden { RenderLayers::none() } else { seen_by_the_player() };
        eye.iter_mut().for_each(|mut it| *it = layers.clone());
        *rests = hidden;
    }
    if hidden {
        small.iter_mut().filter(|it| it.is_active).for_each(|mut it| it.is_active = false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mirror::UnderWater;

    #[test]
    fn a_page_that_covers_the_street_stops_its_drawing_until_the_ride() {
        let mut app = App::new();
        app.init_resource::<Page>().add_plugins(HiddenStreetPlugin);
        let eye = app.world_mut().spawn((Camera3d::default(), seen_by_the_player())).id();
        let water = app.world_mut().spawn((Camera3d::default(), UnderWater)).id();
        let sees = |app: &mut App| {
            app.update();
            let world = app.world();
            let layers = world.get::<RenderLayers>(eye).expect("the camera has layers");
            let active = |it| world.get::<Camera>(it).is_some_and(|camera| camera.is_active);
            // The page itself needs the camera of the player.
            assert!(active(eye));
            (layers.intersects(&RenderLayers::layer(0)), active(water))
        };
        assert_eq!(sees(&mut app), (true, true));

        app.world_mut().resource_mut::<Page>().ask_first();
        app.insert_resource(Veil::default());
        assert_eq!(sees(&mut app), (true, true), "the town still comes");
        app.world_mut().remove_resource::<Veil>();
        assert_eq!(sees(&mut app), (false, false));

        *app.world_mut().resource_mut::<Page>() = Page::default();
        assert!(sees(&mut app).0);
    }
}
