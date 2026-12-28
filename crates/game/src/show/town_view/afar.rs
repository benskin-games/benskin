//! The two copies of a detailed building that show from halfway and from far. Each has few triangles and a small
//! picture of its own. Most houses that a player sees stand far away, where a pixel is as wide as a hand.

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

/// The numbers of these looks. The three others are in `Looks::meshes`.
pub(super) const AFAR: u8 = 3;
pub(super) const HALFWAY: u8 = 4;
/// Both, with what `Files` calls them.
const COPIES: [(u8, &str); 2] = [(HALFWAY, "halfway"), (AFAR, "afar")];

/// The mesh and what it wears.
pub(super) type Copy = (Mesh, StandardMaterial);
/// One thing for each of `COPIES`.
pub(super) type Each<T> = [Option<T>; 2];

/// The file with the copy of this look, if it shows one.
pub(super) fn file_of(look: Look) -> Option<String> {
    let whole = look.large_picture().filter(|whole| whole.starts_with("building-"))?;
    // What is low goes before, or so soon after that the copy has no time to show.
    let goes = ranges::fade(look.reach(Level::Full).middle).start;
    (goes >= FROM_AFAR).then(|| format!("{whole}-afar"))
}

/// The same for the copy that shows halfway. The game knows how to do without it.
fn halfway_of(look: Look) -> Option<String> {
    file_of(look).map(|afar| afar.replace("-afar", "-halfway"))
}

/// The files of both, with their names in `Files`.
pub(super) fn files_of(look: Look) -> impl Iterator<Item = (&'static str, String)> {
    let files = [halfway_of(look), file_of(look)];
    COPIES.into_iter().zip(files).filter_map(|((_, name), file)| Some((name, file?)))
}

/// Whether this is the file of a copy.
pub(super) fn is_a_copy(file: &str) -> bool {
    COPIES.iter().any(|(_, name)| file.ends_with(&format!("-{name}.glb")))
}

/// Takes the copies out of their files.
pub(super) fn read(look: Look, files: &Files, models: &Models) -> Each<Copy> {
    COPIES.map(|(_, name)| read_one(look, name, files, models))
}

fn read_one(look: Look, name: &str, files: &Files, models: &Models) -> Option<Copy> {
    let place = look.textured().first()?.place;
    let (_, file) = files.iter().find(|it| it.0 == name)?;
    let copy = models.join(file, |_| true).zip(models.paint_of(file));
    if copy.is_none() {
        error!(
            "cannot load the copy {name} of {look:?}. Install the game again, or restore the file from git."
        );
    }
    copy.map(|(mesh, paint)| (mesh.transformed_by(place), paint))
}

/// The copies of a building that is made, with moss on its roof where the building has some. Without its file, the
/// light copy goes on in the place of one.
pub(super) fn finished(look: Look, copies: Each<Copy>, made: &Made) -> Each<Copy> {
    copies.map(|copy| finished_one(look, copy, made))
}

fn finished_one(look: Look, copy: Option<Copy>, made: &Made) -> Option<Copy> {
    file_of(look)?;
    let Some((mut mesh, paint)) = copy else {
        return Some((made.meshes[1].clone(), made.paint.clone()?));
    };
    if !made.tops.is_empty() {
        weather(&mut mesh, &made.tops);
    }
    Some((mesh, paint))
}

/// Adds the copies to a building that gets its models.
pub(super) fn put(
    look: Look,
    looks: &Looks,
    level: Level,
    place: Transform,
    thing: &mut ChildSpawnerCommands,
) {
    let copies = looks.afar.get(&look).into_iter().flatten().zip(COPIES);
    for ((mesh, paper), (detail, _)) in
        copies.filter_map(|(copy, which)| Some((copy.as_ref()?, which)))
    {
        let mut copy = thing.spawn((
            Detail(detail),
            Streamed,
            Mesh3d(mesh.clone()),
            ranges::range(look, detail, level, false),
            place,
        ));
        match paper {
            Paper::Plain(paint) => copy.insert(MeshMaterial3d(paint.clone())),
            Paper::Mossy(paint) => copy.insert(MeshMaterial3d(paint.clone())),
        };
    }
}
