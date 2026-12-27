//! Leaves the colours of film away on a graphics chip that has no room for them.
//!
//! With them, Bevy gives one more picture to every shader of the street, also when the film needs none.
//! The ground and the houses then read 17, and OpenGL allows 16 on an old phone: the drawing fails, and
//! the game stops.

use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*, render::renderer::RenderDevice};

/// How many pictures a shader of the street reads together with the one of the film.
const PICTURES_WITH_FILM: u32 = 17;

/// Shows plain colours where the graphics chip cannot read enough pictures.
pub struct PlainFilmPlugin;

impl Plugin for PlainFilmPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, take_the_film_out.run_if(has_no_room));
    }
}

fn has_no_room(device: Option<Res<RenderDevice>>) -> bool {
    device.is_some_and(|device| {
        device.limits().max_sampled_textures_per_shader_stage < PICTURES_WITH_FILM
    })
}

fn take_the_film_out(mut cameras: Query<&mut Tonemapping, Changed<Tonemapping>>) {
    for mut film in &mut cameras {
        film.set_if_neq(Tonemapping::None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chip_without_room_gets_no_film() {
        let mut app = App::new();
        app.add_systems(Last, take_the_film_out);
        let camera = app.world_mut().spawn(Tonemapping::AcesFitted).id();
        app.update();
        assert_eq!(app.world().get::<Tonemapping>(camera), Some(&Tonemapping::None));
    }

    #[test]
    fn without_a_graphics_chip_nothing_changes() {
        let mut app = App::new();
        app.add_plugins(PlainFilmPlugin);
        let camera = app.world_mut().spawn(Tonemapping::AcesFitted).id();
        app.update();
        assert_eq!(app.world().get::<Tonemapping>(camera), Some(&Tonemapping::AcesFitted));
    }
}
