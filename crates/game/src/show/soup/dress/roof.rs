//! The detail of a roof: the ribs of its sheets, the boards along its edges, the ends of its beams,
//! and the caps where two slopes meet.

use std::{collections::HashMap, f32::consts::TAU};

use bevy::prelude::*;

use super::{
    super::{Part, SAME},
    pieces::{Paint, Pieces},
    slab::Slab,
};
use crate::finish::Stuff;

/// From one rib to the next, in metres, and how high a rib is over the middle of the sheet.
const RIB: f32 = 0.16;
const HEIGHT: f32 = 0.016;
/// Flat pieces from one rib to the next.
const STEPS: u16 = 4;
/// The board along an edge: how high and how thick, in metres.
const BOARD: (f32, f32) = (0.15, 0.03);
/// How far the board stands back from the end of the sheets, in metres.
const BACK: f32 = 0.09;
/// From one beam to the next, and how thick, high and long the end that shows is, in metres.
const BEAMS: f32 = 0.85;
const BEAM: Vec3 = Vec3::new(0.055, 0.1, 0.6);
/// A shorter row of sheets is an awning or a patch, in metres.
const LONG_ROW: f32 = 2.4;
/// No board hangs lower than this, in metres.
const OVER_THE_HEAD: f32 = 2.1;
const WOOD: Color = Color::srgb_u8(0x6b, 0x48, 0x31);
/// The cap over two slopes: how wide and how thick, in metres.
const CAP: (f32, f32) = (0.2, 0.05);

/// The three directions of a sheet that slopes: across, down along it, and out of it.
struct Slope {
    across: Vec3,
    down: Vec3,
    out: Vec3,
    /// Half of its width and half of its length, in metres.
    half: Vec2,
}

fn slope(slab: &Slab) -> Slope {
    let out = slab.ways[0] * slab.ways[0].y.signum();
    let first_is_level = slab.ways[1].y.abs() <= slab.ways[2].y.abs();
    let (level, steep) = if first_is_level { (1, 2) } else { (2, 1) };
    let down = -slab.ways[steep] * slab.ways[steep].y.signum();
    let half = Vec2::new(slab.half[level], slab.half[steep]);
    Slope { across: out.cross(down), down, out, half }
}

/// Whether it is one metal sheet of a roof: thin, sloping, grey or rusty.
pub(super) fn is_a_sheet(slab: &Slab) -> bool {
    let is_sloping = (0.5..0.9998).contains(&slab.ways[0].y.abs());
    if !(is_sloping && slab.half[0] < 0.045 && (slab.is_grey() || slab.is_earth())) {
        return false;
    }
    let Slope { across, half, .. } = slope(slab);
    across.y.abs() < 0.02 && (0.12..0.7).contains(&half.x) && half.y > 0.25
}

/// The sheet with real ribs.
pub(super) fn add_ribs(new: &mut Pieces, sheet: &Slab) {
    let Slope { across, down, out, half } = slope(sheet);
    let paint = Paint { color: sheet.color, stuff: Stuff::RibbedSheet };
    let ribs = (2.0 * half.x / RIB).round().max(1.0);
    let steps = ribs as u16 * STEPS;
    let top = sheet.middle + out * (sheet.half[0] - HEIGHT);
    // A corner on the wave, and which way the sheet looks there.
    let on_the_wave = |step: u16| {
        let turn = f32::from(step) / f32::from(STEPS) * TAU;
        let steep = HEIGHT * TAU * ribs / (2.0 * half.x);
        let at = across * half.x * (2.0 * f32::from(step) / f32::from(steps) - 1.0);
        (top + at + out * HEIGHT * turn.cos(), (out + across * steep * turn.sin()).normalize())
    };
    let end = down * half.y;
    let bottom = -out * (2.0 * sheet.half[0] - HEIGHT);
    for step in 0..steps {
        let ((one, light), (next, light_next)) = (on_the_wave(step), on_the_wave(step + 1));
        new.bent_face(
            [one + end, next + end, next - end, one - end],
            [light, light_next, light_next, light],
            paint,
        );
        // Under the wave it is dark, so the edge of the sheet looks thin.
        let under = |corner: Vec3| corner - out * (corner - top - bottom).dot(out);
        new.face([under(one) + end, under(next) + end, next + end, one + end], paint.times(0.4));
    }
    let side = across * half.x;
    let (under, crest) = (top + bottom, top + out * HEIGHT);
    new.face(
        [under - side - end, under + side - end, under + side + end, under - side + end],
        paint.times(0.7),
    );
    for (side, turns) in [(side, false), (-side, true)] {
        let mut corners =
            [under + side + end, under + side - end, crest + side - end, crest + side + end];
        if turns {
            corners.reverse();
        }
        new.face(corners, paint.times(0.7));
    }
}

/// Sheets beside each other whose lower ends make one straight edge.
struct Row {
    slope: Slope,
    /// The middle of the lower end of its first sheet, under the sheet.
    end: Vec3,
    /// How far it goes to both sides of that, in metres.
    from: f32,
    to: f32,
}

/// The boards and the ends of the beams under each row of sheets.
pub(super) fn add_eaves(new: &mut Pieces, sheets: &[Slab]) {
    let mut rows: Vec<Row> = Vec::new();
    for sheet in sheets {
        let slope = slope(sheet);
        let end = sheet.middle + slope.down * slope.half.y - slope.out * sheet.half[0];
        // A sheet that is half rusty is two parts: only the lower one has an edge.
        let further = end + slope.down * 0.1 + slope.out * sheet.half[0];
        let goes_on = |other: &Slab| {
            let way = further - other.middle;
            (0..3).all(|at| way.dot(other.ways[at]).abs() < other.half[at] + 0.03)
        };
        if sheets.iter().any(goes_on) {
            continue;
        }
        let same = rows.iter_mut().find(|row| {
            let way = end - row.end;
            let along = way.dot(row.slope.across);
            row.slope.out.dot(slope.out) > 0.999
                && (way - row.slope.across * along).length() < 0.08
                && (row.from - 0.8..row.to + 0.8).contains(&along)
        });
        if let Some(row) = same {
            let along = (end - row.end).dot(row.slope.across);
            row.from = row.from.min(along - slope.half.x);
            row.to = row.to.max(along + slope.half.x);
        } else {
            rows.push(Row { from: -slope.half.x, to: slope.half.x, slope, end });
        }
    }
    let paint = Paint::new(WOOD, Stuff::Wood);
    for Row { slope: Slope { across, down, out, half }, end, from, to } in rows {
        if to - from < LONG_ROW || end.y < OVER_THE_HEAD + BOARD.0 {
            continue;
        }
        let ahead = Vec3::new(down.x, 0.0, down.z).normalize_or_zero();
        let middle = end + across * from.midpoint(to) - down * BACK;
        let length = (to - from) / 2.0;
        let wide = [across * (length - 0.03), Vec3::Y * BOARD.0 / 2.0, ahead * BOARD.1 / 2.0];
        new.board(middle - Vec3::Y * BOARD.0 / 2.0, wide, Vec3::Y, paint);
        // At both ends of the roof, a board goes up with the slope.
        for side in [from + 0.03, to - 0.03] {
            let long = [down * half.y, out * BOARD.0 / 2.0, across * BOARD.1 / 2.0];
            let at = end + across * side - down * half.y - out * BOARD.0 / 2.0;
            new.board(at, long, out, paint);
        }
        let beams = ((to - from) / BEAMS).round().max(2.0) as u16;
        for beam in 1..beams {
            let side = from + (to - from) * f32::from(beam) / f32::from(beams);
            let long = [down * BEAM.z / 2.0, out * BEAM.y / 2.0, across * BEAM.x / 2.0];
            let at = end + across * side - down * (BACK + BEAM.z / 2.0) - out * BEAM.y / 2.0;
            new.board(at, long, out, paint.times(0.8));
        }
    }
}

/// Puts a cap on each long edge where two slopes of one roof meet.
pub(super) fn add_ridges(new: &mut Pieces, part: &Part) {
    /// A shorter edge needs none, in metres.
    const LONG: f32 = 1.2;
    if part.size().xz().min_element() < 2.0 {
        return;
    }
    let name = |corner: Vec3| (corner / SAME).round().as_ivec3().to_array();
    let mut edges: HashMap<_, (Vec3, Vec3)> = HashMap::new();
    for triangle in &part.triangles {
        let normal = triangle.cross().normalize_or_zero();
        if !(0.2..0.98).contains(&normal.y) {
            continue;
        }
        for side in 0..3 {
            let (one, other) = (triangle.corners[side], triangle.corners[(side + 1) % 3]);
            let Some((from, before)) = edges.remove(&(name(other), name(one))) else {
                edges.insert((name(one), name(other)), (one, normal));
                continue;
            };
            debug_assert!(name(from) == name(other));
            let (along, is_fold) = (one - other, before.dot(normal) < 0.93);
            let goes_out = before.cross(normal).dot(along).abs() > 0.0
                && (triangle.corners[(side + 2) % 3] - one).dot(before) < 0.0;
            if is_fold && goes_out && along.length() > LONG {
                let up = (before + normal).normalize_or(Vec3::Y);
                let side = along.cross(up).normalize_or_zero();
                let half = [along / 2.0, side * CAP.0 / 2.0, up * CAP.1 / 2.0];
                let paint = Paint { color: triangle.color, stuff: Stuff::Plain };
                new.board(one.midpoint(other), half, -up, paint.times(0.9));
            }
        }
    }
}
