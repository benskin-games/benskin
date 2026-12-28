//! The copy of a detailed building that shows from far. It has few triangles and a small picture of its own.
//! Most houses that a player sees stand that far away, where a pixel is as wide as a hand.

use bevy::prelude::*;

use super::{
    Detail, Looks,
    files::Files,
    looks::Paper,
    making::Made,
    parts::Models,
    ranges::{self, FROM_AFAR},
};
use crate::{ground::Streamed, soup::weather, town_look::Look};
use benskin_sim::quality::Level;

/// The number of this look. The three others are in `Looks::meshes`.
pub(super) const AFAR: u8 = 3;
/// What `Files` calls it.
pub(super) const NAME: &str = "afar";

/// The mesh and what it wears.
pub(super) type Copy = (Mesh, StandardMaterial);

/// The file with the copy of this look, if it shows one.
pub(super) fn file_of(look: Look) -> Option<String> {
    let whole = look.large_picture().filter(|whole| whole.starts_with("building-"))?;
    // What is low goes before, or so soon after that the copy has no time to show.
    let goes = ranges::fade(look.reach(Level::Full).middle).start;
    (goes >= FROM_AFAR).then(|| format!("{whole}-afar"))
}

/// Takes the copy out of its file.
pub(super) fn read(look: Look, files: &Files, models: &Models) -> Option<Copy> {
    let place = look.textured().first()?.place;
    let (_, file) = files.iter().find(|it| it.0 == NAME)?;
    let copy = models.join(file, |_| true).zip(models.paint_of(file));
    if copy.is_none() {
        error!(
            "cannot load the copy for afar of {look:?}. Install the game again, or restore the file from git."
        );
    }
    copy.map(|(mesh, paint)| (mesh.transformed_by(place), paint))
}

/// The copy of a building that is made, with moss on its roof where the building has some. Without its file, the
/// light copy goes on in its place.
pub(super) fn finished(look: Look, copy: Option<Copy>, made: &Made) -> Option<Copy> {
    file_of(look)?;
    let Some((mut mesh, paint)) = copy else {
        return Some((made.meshes[1].clone(), made.paint.clone()?));
    };
    if !made.tops.is_empty() {
        weather(&mut mesh, &made.tops);
    }
    Some((mesh, paint))
}

/// Adds the copy to a building that gets its models.
pub(super) fn put(
    look: Look,
    looks: &Looks,
    level: Level,
    place: Transform,
    thing: &mut ChildSpawnerCommands,
) {
    let Some((mesh, paper)) = looks.afar.get(&look) else { return };
    let mut copy = thing.spawn((
        Detail(AFAR),
        Streamed,
        Mesh3d(mesh.clone()),
        ranges::range(look, AFAR, level, false),
        place,
    ));
    match paper {
        Paper::Plain(paint) => copy.insert(MeshMaterial3d(paint.clone())),
        Paper::Mossy(paint) => copy.insert(MeshMaterial3d(paint.clone())),
    };
}
