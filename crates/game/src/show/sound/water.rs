//! What the player hears of the rivers and of the sea.

use benskin_sim::water::Murmur;
use bevy::prelude::*;

use super::Sound;
use crate::{on_foot::Player, river_level::RiverLevel};

/// The water around the player now.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub(super) struct Around(Murmur);

impl Around {
    /// The volume of the water, before its place in the mix. None for any other sound.
    pub(super) fn volume(&self, sound: Sound) -> Option<f32> {
        match sound {
            Sound::RiverTorrent => Some(self.0.rush),
            Sound::RiverCalm => Some(self.0.calm),
            Sound::SeaWaves => Some(self.0.waves),
            _ => None,
        }
    }
}

pub(super) struct WaterSoundsPlugin;

impl Plugin for WaterSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Around>().add_systems(Update, listen);
    }
}

fn listen(player: Player, rivers: RiverLevel, mut around: ResMut<Around>) {
    let at = player.place().translation;
    around.0 =
        rivers.waters().map_or_else(Murmur::default, |it| it.murmur(at.x, at.z, rivers.flood()));
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::Map;

    use super::*;
    use crate::{bike::Bike, ground::Town, on_foot::OnFoot};

    /// The volumes of the torrent, of the calm river and of the waves around the bike, and then
    /// around the driver once he walks somewhere else.
    fn volumes(bike: (f32, f32), walker: Option<(f32, f32)>) -> [f32; 3] {
        let at = |(x, z): (f32, f32)| Transform::from_xyz(x, 0.0, z);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, WaterSoundsPlugin)).insert_resource(Town(Map::first(21)));
        app.world_mut().spawn((Bike, at(bike)));
        if let Some(walker) = walker {
            app.world_mut().spawn((OnFoot { view: 0.0 }, at(walker)));
        }
        app.update();
        let around = app.world().resource::<Around>();
        [Sound::RiverTorrent, Sound::RiverCalm, Sound::SeaWaves]
            .map(|it| around.volume(it).unwrap())
    }

    #[test]
    fn each_water_of_the_town_has_its_own_sound() {
        let waters = Map::first(21).waters;
        let middle = |points: &[(f32, f32)]| points[points.len() / 3];
        let [brook, deep] = [true, false].map(|shallow| {
            let mut rivers = waters.rivers.iter().filter(|it| it.is_shallow() == shallow);
            middle(rivers.next().unwrap().points())
        });
        let [rush, calm, _] = volumes(brook, None);
        assert!(rush > 0.5 && calm < 0.1, "{rush} {calm}");
        let [rush, calm, _] = volumes(deep, None);
        assert!(rush < 0.1 && calm > 0.5, "{rush} {calm}");
        assert!(volumes(middle(waters.shore()), None)[2] > 0.9);
        assert!(volumes(deep, Some(brook))[0] > 0.5, "on foot, he hears what is around him");
    }
}
