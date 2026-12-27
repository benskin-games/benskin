//! The sign beside the dam. It promises the end of the works for a day that goes back each night, and
//! the promise of the day before is crossed out.

use benskin_sim::{dam::Dam, story::Language};
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::{RED, WOOD, add, letters, letters::Line, of};
use crate::{
    finish::TownPaint, ground::Works, soup::Soup, speech::Spoken, town_view::fade,
    weather::DaysBefore,
};

const BOARD: Color = Color::srgb_u8(0xe9, 0xe4, 0xd4);
const BLUE: Color = Color::srgb_u8(0x1d, 0x3f, 0x7c);
/// How high the board is, and how far its paint is in front of it, in metres.
const HIGH: f32 = 1.75;
const PAINT: f32 = 0.012;
/// Up to here one sees the letters, and up to here the board, in metres.
const LETTERS_SHOW: f32 = 45.0;
const BOARD_SHOWS: f32 = 160.0;

/// The letters on the sign.
#[derive(Component)]
pub(super) struct Promise;

/// The board and its two posts, as the dam sees them.
fn board() -> Soup {
    let (wide, top, thick) = Dam::SIGN_SIZE;
    let half = Vec3::new(wide, HIGH, thick * 0.4) / 2.0;
    let middle = Vec3::Y * (top - half.y);
    let mut soup = Soup::flat([]);
    add(&mut soup, middle - half, middle + half, BOARD);
    for side in [-1.0_f32, 1.0] {
        let foot = Vec3::new(side * (half.x - 0.3), 0.0, 0.0);
        let thick = Vec3::new(0.05, 0.0, thick / 2.0 - 0.005);
        // The board hides the post, but for its foot and its end.
        add(&mut soup, foot - thick - Vec3::Y * 0.6, foot + thick + Vec3::Y * (top - HIGH), WOOD);
        add(&mut soup, foot - thick + Vec3::Y * top, foot + thick + Vec3::Y * (top + 0.12), WOOD);
    }
    soup
}

/// What somebody painted on it for who reads it on this day.
fn promise(language: Language, day: u32) -> Soup {
    let (title, soon, word) = match language {
        Language::Fr => ("FIN DES TRAVAUX :", "BIENTÔT", "JOUR"),
        Language::En => ("WORKS END:", "SOON", "DAY"),
    };
    let low = Dam::SIGN_SIZE.1 - HIGH;
    let mut soup = Soup::flat([]);
    let mut line = |text: &str, up: f32, high: f32, color: Color| {
        let at = Vec2::new(0.0, low + up);
        Line { text, at, high, color: of(color) }.paint(&mut soup)
    };
    line(title, 1.43, 0.165, BLUE);
    line(soon, 0.9, 0.32, BLUE);
    let wide = line(&format!("{word} {}", Dam::promised(day.saturating_sub(1))), 0.57, 0.19, BLUE);
    line(&format!("{word} {}", Dam::promised(day)), 0.14, 0.29, RED);
    let end = Vec2::new(wide / 2.0 + 0.08, 0.05);
    let middle = Vec2::new(0.0, low + 0.665);
    letters::stroke(&mut soup, (middle - end, middle + end), 0.045, of(RED));
    // One reads it from both sides.
    let mut both = Soup::flat([]);
    let out = Vec3::Z * (Dam::SIGN_SIZE.2 * 0.2 + PAINT);
    for turn in [Quat::IDENTITY, Quat::from_rotation_y(std::f32::consts::PI)] {
        both.add(&soup, Transform::from_translation(turn * out).with_rotation(turn));
    }
    both
}

fn today(days: Option<&DaysBefore>) -> u32 {
    days.map_or(0, |days| days.0).saturating_add(1)
}

fn language(spoken: Option<&Spoken>) -> Language {
    spoken.map_or(Language::Fr, |spoken| spoken.0)
}

/// Puts the sign beside a new dam.
pub(super) fn put_up(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    paint: Res<TownPaint>,
    (days, spoken): (Option<Res<DaysBefore>>, Option<Res<Spoken>>),
    new: Query<Entity, Added<Works>>,
) {
    let (aside, up) = Dam::SIGN;
    let turn = Quat::from_rotation_y(Dam::SIGN_TURNS);
    let place = Transform::from_xyz(aside, 0.0, up).with_rotation(turn);
    for dam in &new {
        let promise = promise(language(spoken.as_deref()), today(days.as_deref()));
        let shows = |end| VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: fade(end),
            use_aabb: false,
        };
        commands.spawn((
            ChildOf(dam),
            Mesh3d(meshes.add(board().finished().mesh())),
            MeshMaterial3d(paint.0.clone()),
            place,
            shows(BOARD_SHOWS),
        ));
        commands.spawn((
            ChildOf(dam),
            Promise,
            Mesh3d(meshes.add(promise.mesh())),
            MeshMaterial3d(paint.0.clone()),
            place,
            shows(LETTERS_SHOW),
        ));
    }
}

/// Paints the sign again after a night, or for a player who reads another language.
pub(super) fn paint_again(
    mut meshes: ResMut<Assets<Mesh>>,
    (days, spoken): (Option<Res<DaysBefore>>, Option<Res<Spoken>>),
    mut signs: Query<&mut Mesh3d, With<Promise>>,
) {
    let is_new = days.as_ref().is_some_and(DetectChanges::is_changed)
        || spoken.as_ref().is_some_and(DetectChanges::is_changed);
    if !is_new {
        return;
    }
    for mut sign in &mut signs {
        let promise = promise(language(spoken.as_deref()), today(days.as_deref()));
        sign.0 = meshes.add(promise.mesh());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letters_fit_on_the_board_in_both_languages() {
        for language in [Language::Fr, Language::En] {
            for day in [1, 12, 365, 4_000] {
                let promise = promise(language, day);
                assert!((100..1_200).contains(&promise.len()), "{}", promise.len());
                let mesh = promise.mesh();
                let Some(corners) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                    unreachable!("a mesh has corners")
                };
                let (wide, top, _) = Dam::SIGN_SIZE;
                for [x, y, _] in corners.as_float3().unwrap() {
                    assert!(x.abs() < wide / 2.0 - 0.02, "{language:?} {day}: {x} m aside");
                    assert!((top - HIGH + 0.02..top - 0.02).contains(y), "{day}: {y} m high");
                }
            }
        }
    }

    #[test]
    fn a_night_paints_another_promise() {
        let mut app = App::new();
        app.insert_resource(DaysBefore(4)).insert_resource(Spoken(Language::Fr));
        app.init_resource::<Assets<Mesh>>().add_systems(Update, paint_again);
        let sign = app.world_mut().spawn((Promise, Mesh3d::default())).id();
        let shown = |app: &App| app.world().get::<Mesh3d>(sign).unwrap().0.id();
        app.update();
        let first = shown(&app);
        app.update();
        assert_eq!(shown(&app), first, "nobody paints during the day");
        app.world_mut().resource_mut::<DaysBefore>().0 += 1;
        app.update();
        assert_ne!(shown(&app), first);
    }
}
