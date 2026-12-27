//! Shows the dam that nobody finished: bare concrete, the iron rods that wait for the next metre, a few
//! boards, bags of cement that the rain made hard, and the red ribbon of the day it was opened.

mod letters;
mod sign;

use benskin_sim::{dam::Dam, quality::Level};
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use crate::{
    finish::TownPaint,
    ground::Works,
    quality::{self, QualityChoice},
    soup::Soup,
    town_view::fade,
};

const CONCRETE: Color = Color::srgb_u8(0x9a, 0x96, 0x8d);
/// Where each day of work stopped, the concrete has a darker line.
const SEAM: Color = Color::srgb_u8(0x74, 0x70, 0x68);
const RUST: Color = Color::srgb_u8(0x7a, 0x3f, 0x22);
const WOOD: Color = Color::srgb_u8(0x8f, 0x6b, 0x43);
const BAG: Color = Color::srgb_u8(0xb5, 0xa9, 0x92);
const RED: Color = Color::srgb_u8(0xc4, 0x16, 0x1c);

/// From one rod to the next, how thick it is, and how far it comes out of the concrete, in metres.
const ROD: (f32, f32, f32) = (1.1, 0.05, 1.0);
/// The workers poured this much in a day, in metres.
const POURED: f32 = 1.4;
/// Up to here one sees the rods, and up to here the dam, in metres.
const RODS_SHOW: f32 = 70.0;
const SHOWS: (f32, f32) = (420.0, 1_400.0);

/// Shows the dam.
pub struct DamViewPlugin;

impl Plugin for DamViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            ((dress, sign::put_up).run_if(resource_exists::<TownPaint>), sign::paint_again),
        );
    }
}

fn of(color: Color) -> [f32; 4] {
    color.to_linear().to_f32_array()
}

/// Adds a box between two corners.
fn add(soup: &mut Soup, from: Vec3, to: Vec3, color: Color) {
    soup.add(&Soup::boxed(from.midpoint(to), to - from, of(color)), Transform::IDENTITY);
}

/// The concrete, the boards, the bags and the ribbon.
fn works() -> Soup {
    let mut soup = Soup::flat([]);
    for block in &Dam::BLOCKS {
        let ((from, to), half) = (block.across, block.half);
        let low = Vec3::new(from, Dam::FOOT, -half);
        add(&mut soup, low, Vec3::new(to, block.top, half), CONCRETE);
        let days = (block.top / POURED).ceil() as u16;
        for day in 0..days {
            let height = f32::from(day) * POURED + 0.3;
            let out = 0.03;
            let low = Vec3::new(from - out, height, -half - out);
            add(&mut soup, low, Vec3::new(to + out, height + 0.05, half + out), SEAM);
        }
    }
    // Boards still lean on the highest step, and some lie beside it.
    for (number, lean) in [0.16_f32, 0.2, 0.13, 0.24].into_iter().enumerate() {
        let board = Soup::boxed(Vec3::Y * 1.7, Vec3::new(0.28, 3.4, 0.05), of(WOOD));
        let foot = Vec3::new(17.2 + number as f32 * 0.9, 0.0, 1.35 + 3.4 * lean);
        let place = Transform::from_translation(foot).with_rotation(Quat::from_rotation_x(-lean));
        soup.add(&board, place);
    }
    for bag in 0..7_u8 {
        let (row, column) = (bag / 4, f32::from(bag % 4));
        let shift = f32::from(row) * 0.4;
        let low = Vec3::new(12.6 + shift + column * 0.8, 0.24 * f32::from(row), 2.6);
        add(&mut soup, low, low + Vec3::new(0.74, 0.23, 0.5), BAG);
    }
    ribbon(&mut soup);
    soup
}

/// Two posts beside the wall and the ribbon between them, with its bow. Nobody ever cut it.
fn ribbon(soup: &mut Soup) {
    const POSTS: (f32, f32) = (13.0, 20.0);
    const PARTS: u8 = 8;
    let z = 4.6;
    for x in [POSTS.0, POSTS.1] {
        add(soup, Vec3::new(x - 0.05, 0.0, z - 0.05), Vec3::new(x + 0.05, 1.25, z + 0.05), WOOD);
    }
    let at = |part: u8| {
        let share = f32::from(part) / f32::from(PARTS);
        let hangs = 0.35 * 4.0 * share * (1.0 - share);
        Vec3::new(POSTS.0 + (POSTS.1 - POSTS.0) * share, 1.15 - hangs, z)
    };
    for part in 0..PARTS {
        let (from, to) = (at(part), at(part + 1));
        let turn = Quat::from_rotation_arc(Vec3::X, (to - from).normalize());
        let piece = Vec3::new(from.distance(to) + 0.02, 0.14, 0.02);
        let place = Transform::from_translation(from.midpoint(to)).with_rotation(turn);
        soup.add(&Soup::boxed(Vec3::ZERO, piece, of(RED)), place);
    }
    let middle = at(PARTS / 2);
    for side in [-1.0_f32, 1.0] {
        let loops = Transform::from_translation(middle + Vec3::new(side * 0.2, 0.1, 0.03))
            .with_rotation(Quat::from_rotation_z(side * 0.5));
        soup.add(&Soup::boxed(Vec3::ZERO, Vec3::new(0.4, 0.2, 0.05), of(RED)), loops);
        let ends = Transform::from_translation(middle + Vec3::new(side * 0.1, -0.3, 0.03))
            .with_rotation(Quat::from_rotation_z(side * 0.25));
        soup.add(&Soup::boxed(Vec3::ZERO, Vec3::new(0.12, 0.5, 0.02), of(RED)), ends);
    }
}

/// The iron rods on top of every block.
fn rods() -> Soup {
    let mut soup = Soup::flat([]);
    let (apart, thick, long) = ROD;
    for block in &Dam::BLOCKS {
        let (from, to) = block.across;
        let count = ((to - from - 0.4) / apart).floor() as u16;
        for number in 0..=count {
            for side in [-1.0_f32, 1.0] {
                // No two of them are as long, and most are bent a little.
                let odd = (f32::from(number) * 2.4 + side + from).sin();
                let foot = Vec3::new(
                    from + 0.2 + f32::from(number) * apart,
                    block.top - 0.05,
                    side * (block.half - 0.2),
                );
                let rod = Vec3::new(thick, long * (0.85 + 0.3 * odd), thick);
                let rod = Soup::boxed(Vec3::Y * rod.y / 2.0, rod, of(RUST));
                let lean = Quat::from_rotation_z(0.12 * odd);
                soup.add(&rod, Transform::from_translation(foot).with_rotation(lean));
            }
        }
    }
    soup
}

/// Up to where the works show on this level, and the rods.
fn ranges(level: Level) -> [f32; 2] {
    let works = if level.is_light() { SHOWS.0 } else { SHOWS.1 };
    [works, RODS_SHOW]
}

fn dress(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    paint: Res<TownPaint>,
    choice: Option<Res<QualityChoice>>,
    new: Query<Entity, Added<Works>>,
) {
    let level = quality::now(choice);
    for dam in &new {
        commands.entity(dam).insert(Visibility::default());
        for (soup, end) in [works(), rods()].into_iter().zip(ranges(level)) {
            commands.spawn((
                ChildOf(dam),
                Mesh3d(meshes.add(soup.finished().mesh())),
                MeshMaterial3d(paint.0.clone()),
                VisibilityRange { start_margin: 0.0..0.0, end_margin: fade(end), use_aabb: false },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dam_costs_few_triangles() {
        let (works, rods) = (works().len(), rods().len());
        assert!((200..900).contains(&works), "{works}");
        assert!((200..1_200).contains(&rods), "{rods}");
    }
}
