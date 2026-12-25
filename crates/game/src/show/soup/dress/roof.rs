//! The detail of a roof: the ribs of its sheets, the boards along its edges, the ends of its beams,
//! and the caps where two slopes meet.

use std::{collections::HashMap, f32::consts::TAU};

use bevy::prelude::*;

use super::{
    super::{Part, SAME, Triangle},
    pieces::{Paint, Pieces},
    slab::Slab,
};
use crate::finish::Stuff;

/// From one rib to the next, in metres, and how high a rib is over the middle of the sheet.
const RIB: f32 = 0.16;
const HEIGHT: f32 = 0.016;
/// How far the ribs lie over the sheet of the file, in metres: in many files, the wall under the
/// roof reaches into the sheet.
const LIFT: f32 = 0.02;
/// Flat pieces from one rib to the next.
const STEPS: u16 = 6;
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
/// How long and how thick one tile over the edge of two slopes is, in metres.
struct Cap {
    long: f32,
    radius: f32,
}
const CAP: Cap = Cap { long: 0.42, radius: 0.105 };
/// The radius of the round lip along the lower edge of a closed roof, in metres.
const LIP: f32 = 0.05;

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
    across.y.abs() < 0.02 && (0.12..0.7).contains(&half.x) && half.y > 0.1
}

/// The flat sheet that lies where this part is, for a sheet that its file folds into sharp waves, or
/// for one fold of it that leans to the side.
pub(super) fn unfolded(part: &Part) -> Option<Slab> {
    /// The deepest folds, in metres.
    const DEEP: f32 = 0.16;
    /// Folds steeper than this are no roof: 1 is flat.
    const FLAT: f32 = 0.5;
    let color = part.triangles[0].color;
    // The folds all run the same way: along the line where two of their faces meet.
    let faces = || part.triangles.iter().map(Triangle::cross).filter(|it| it.y > 0.0);
    let first = faces().max_by(|one, other| one.length().total_cmp(&other.length()))?.normalize();
    let along = faces()
        .map(|it| first.cross(it.normalize_or_zero()))
        .find(|it| (0.1..0.9).contains(&it.length()))
        .map(Vec3::normalize);
    // One fold alone is a board, whose longest side says the way.
    let down = along.or_else(|| Slab::of(part).map(|it| it.ways[2]))?;
    let across = down.cross(Vec3::Y).try_normalize()?;
    let out = across.cross(down) * across.cross(down).y.signum();
    let corners = || part.triangles.iter().flat_map(|it| it.corners);
    let reach = |way: Vec3| {
        let along = || corners().map(|it| it.dot(way));
        (along().fold(f32::MAX, f32::min), along().fold(f32::MIN, f32::max))
    };
    let [wide, long, deep] = [across, down, out].map(reach);
    let half = |(low, high): (f32, f32)| (high - low) / 2.0;
    let middle = |(low, high): (f32, f32)| f32::midpoint(low, high);
    let slab = Slab {
        middle: across * middle(wide) + down * middle(long) + out * middle(deep),
        ways: [out, across, down],
        half: [0.012, half(wide), half(long)],
        color,
    };
    let is_folded = part.triangles.iter().all(|it| {
        let normal = it.cross().normalize_or_zero();
        normal.dot(down).abs() < 0.02 || normal.dot(down).abs() > 0.9
    });
    let is_a_sheet = (slab.is_grey() || slab.is_earth())
        && (FLAT..0.9998).contains(&out.y)
        && (0.12..0.7).contains(&half(wide))
        && half(long) > 0.12;
    (is_folded && is_a_sheet && 2.0 * half(deep) < DEEP).then_some(slab)
}

/// Lifts each sheet that lies on a longer one, such as a patch on a hole, so that their waves do not
/// run through each other.
pub(super) fn lift_patches(sheets: &mut [Slab]) {
    const UP: f32 = 0.03;
    let all = sheets.to_vec();
    for sheet in sheets {
        let lies_on = |other: &Slab| {
            let way = sheet.middle - other.middle;
            let is_over =
                |at: usize, spare: f32| way.dot(other.ways[at]).abs() < other.half[at] - spare;
            other.half[2] > sheet.half[2] + 0.1
                && other.ways[0].dot(sheet.ways[0]) > 0.98
                && way.dot(other.ways[0]).abs() < 0.08
                && is_over(1, 0.0)
                && is_over(2, -sheet.half[2] * 0.8)
        };
        if let Some(under) = all.iter().find(|it| lies_on(it)) {
            let up = (under.middle - sheet.middle).dot(sheet.ways[0]);
            sheet.middle += sheet.ways[0] * (up + UP);
        }
    }
}

/// The sheet with real ribs.
pub(super) fn add_ribs(new: &mut Pieces, sheet: &Slab, all: &[Slab]) {
    let Slope { across, down, out, half } = slope(sheet);
    let paint = Paint { color: sheet.color, stuff: Stuff::RibbedSheet };
    let ribs = (2.0 * half.x / RIB).round().max(1.0);
    let steps = ribs as u16 * STEPS;
    let top = sheet.middle + out * (sheet.half[0] - HEIGHT + LIFT);
    // A corner on the wave, and which way the sheet looks there.
    let on_the_wave = |step: u16| {
        let turn = f32::from(step) / f32::from(STEPS) * TAU;
        let steep = HEIGHT * TAU * ribs / (2.0 * half.x);
        let at = across * half.x * (2.0 * f32::from(step) / f32::from(steps) - 1.0);
        (top + at + out * HEIGHT * turn.cos(), (out + across * steep * turn.sin()).normalize())
    };
    let end = down * half.y;
    // Nobody sees the upper end of a sheet where the next one goes on, or the other slope.
    let above = sheet.middle - end - down * 0.1;
    let is_open_above = !all.iter().any(|it| {
        let way = above - it.middle;
        (0..3).all(|at| way.dot(it.ways[at]).abs() < it.half[at] + 0.25) && it != sheet
    });
    let bottom = -out * (2.0 * sheet.half[0] - HEIGHT + LIFT);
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
        if is_open_above {
            let dark = paint.times(0.4);
            new.face([under(next) - end, under(one) - end, one - end, next - end], dark);
        }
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

/// Puts round caps on each long edge where two slopes of one roof meet, and a round lip along its
/// lower edges.
pub(super) fn add_edges(new: &mut Pieces, part: &Part) {
    /// A shorter edge needs none, in metres.
    const LONG: f32 = 1.2;
    if part.size().xz().min_element() < 2.0 {
        return;
    }
    let name = |corner: Vec3| (corner / SAME).round().as_ivec3().to_array();
    let mut edges: HashMap<_, (Vec3, Vec3, Vec3, [f32; 4])> = HashMap::new();
    for triangle in &part.triangles {
        let normal = triangle.cross().normalize_or_zero();
        let slopes = |normal: Vec3| (0.2..0.98).contains(&normal.y);
        for side in 0..3 {
            let (one, other) = (triangle.corners[side], triangle.corners[(side + 1) % 3]);
            let Some((from, to, before, color)) = edges.remove(&(name(other), name(one))) else {
                edges.insert((name(one), name(other)), (one, other, normal, triangle.color));
                continue;
            };
            let along = to - from;
            let last = triangle.corners[(side + 2) % 3];
            let goes_out = (last - one).dot(before) < -1e-4;
            if !goes_out || along.length() < LONG {
                continue;
            }
            let is_fold = before.dot(normal) < 0.93;
            if slopes(before) && slopes(normal) && is_fold {
                let up = (before + normal).normalize_or(Vec3::Y);
                add_caps(new, [from, to], up, color);
            } else if slopes(before) != slopes(normal) && along.normalize().y.abs() < 0.02 {
                let color = if slopes(before) { color } else { triangle.color };
                let paint = Paint { color, stuff: Stuff::Plain };
                // It goes on around the corner of the roof.
                let further = along.normalize() * LIP * 0.4;
                new.bar([from - further, to + further], [LIP; 2], 8, paint.times(0.9));
            }
        }
    }
}

/// Half pipes in a row, from the lower end to the upper one. Each lies over the one below.
fn add_caps(new: &mut Pieces, ends: [Vec3; 2], up: Vec3, color: [f32; 4]) {
    let [low, high] = if ends[0].y <= ends[1].y { ends } else { [ends[1], ends[0]] };
    let is_of_tiles = color[0] > 1.6 * color[2];
    let paint = Paint { color, stuff: if is_of_tiles { Stuff::Plain } else { Stuff::Sheet } };
    let long = if is_of_tiles { CAP.long } else { 4.0 * CAP.long };
    let caps = (low.distance(high) / long).round().max(1.0) as u16;
    // The lip along the lower edge ends the roof, not the cap.
    let low = low + (high - low).normalize_or_zero() * 2.0 * LIP;
    let sink = up * CAP.radius * 0.35;
    for cap in 0..caps {
        let at = |cap: f32| low.lerp(high, cap / f32::from(caps)) - sink;
        let start = at(f32::from(cap));
        let end = at((f32::from(cap) + 1.15).min(f32::from(caps)));
        // Each one burnt a little longer or shorter than the next.
        let light = 0.84 + 0.05 * f32::from(cap * 7 % 5);
        new.bar([start, end], [CAP.radius, CAP.radius * 0.86], 8, paint.times(light));
    }
}
