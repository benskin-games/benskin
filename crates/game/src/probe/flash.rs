//! Looks at every picture of the game for one that is blurrier than the ones before and after it, and
//! writes the three with all that changed around them: `BENSKIN_FLASH=FOLDER`.

use std::{collections::VecDeque, path::PathBuf, time::Instant};

use bevy::{
    camera::visibility::VisibilityRange,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};

use crate::{
    finish::Finished,
    mirror::Eye,
    town_look::Look,
    town_view::{Detail, Dressed},
};

/// Side of a square of the picture, in pixels.
const TILE: usize = 40;
/// How sharp a square must be to count, as the mean step between two pixels.
const SHARP: f32 = 3.0;
/// A blurred square keeps less than this share.
const KEPT: f32 = 0.72;
/// So many squares make a flash.
const TILES: usize = 10;
/// So many pictures wait, because they come back in another order.
const WAIT: usize = 12;
/// Changes of so many frames are kept, because a picture may come back 110 frames late.
const KEEP: usize = 400;
/// A blur may last so many pictures.
const LASTS: usize = 3;
/// Below this mean step between two pixels, a picture is black.
const BLACK: f32 = 0.3;
/// Up to here, a change is told, in metres.
const NEAR: f32 = 90.0;

pub struct FlashPlugin;

#[derive(Resource)]
struct Watch {
    folder: PathBuf,
    since: Instant,
    frame: u32,
    /// What changed in each of the last frames.
    told: VecDeque<(u32, Vec<String>)>,
    /// The last pictures, by frame, with how sharp each square is.
    seen: VecDeque<(u32, Image, Vec<f32>)>,
    looked: u32,
    /// The most squares that were blurred at once since the last count.
    most: usize,
    /// Flashes whose reports still wait for the frames after them.
    found: u32,
}

#[derive(Component)]
struct Of(u32);

impl Plugin for FlashPlugin {
    fn build(&self, app: &mut App) {
        let Some(folder) = std::env::var_os("BENSKIN_FLASH") else { return };
        app.insert_resource(Watch {
            folder: folder.into(),
            since: Instant::now(),
            frame: 0,
            told: VecDeque::new(),
            seen: VecDeque::new(),
            looked: 0,
            most: 0,
            found: 0,
        })
        .add_systems(First, shoot)
        .add_systems(Last, (tell_assets, tell_things).chain());
    }
}

fn shoot(mut watch: ResMut<Watch>, mut commands: Commands) {
    watch.frame += 1;
    let frame = watch.frame;
    watch.told.push_back((frame, Vec::new()));
    while watch.told.len() > KEEP {
        watch.told.pop_front();
    }
    commands.spawn((Screenshot::primary_window(), Of(frame))).observe(look);
}

fn sharpness(image: &Image) -> Vec<f32> {
    let (width, height) = (image.width() as usize, image.height() as usize);
    let Some(data) = &image.data else { return Vec::new() };
    let (across, down) = (width / TILE, height / TILE);
    let mut all = Vec::with_capacity(across * down);
    for tile in 0..across * down {
        let (left, top) = (tile % across * TILE, tile / across * TILE);
        let mut sum = 0_u32;
        for y in (top..top + TILE).step_by(2) {
            let row = (y * width + left) * 4;
            for x in 0..TILE - 1 {
                sum += u32::from(data[row + 4 * x + 1].abs_diff(data[row + 4 * x + 5]));
            }
        }
        all.push(sum as f32 / (TILE / 2 * (TILE - 1)) as f32);
    }
    all
}

fn look(shot: On<ScreenshotCaptured>, frames: Query<&Of>, mut watch: ResMut<Watch>) {
    let Ok(Of(frame)) = frames.get(shot.entity) else { return };
    let sharp = sharpness(&shot.image);
    watch.looked += 1;
    if watch.looked == 1 || watch.looked.is_multiple_of(500) {
        let mean = sharp.iter().sum::<f32>() / sharp.len().max(1) as f32;
        let most = std::mem::take(&mut watch.most);
        info!(
            "FLASH looked at {} of {} pictures, found {}, usual sharpness {mean:.1}, most squares {most}",
            watch.looked, watch.frame, watch.found
        );
    }
    if sharp.iter().sum::<f32>() < BLACK * sharp.len() as f32 {
        info!("FLASH picture {frame} is black");
        return;
    }
    let place = watch.seen.partition_point(|it| it.0 < *frame);
    watch.seen.insert(place, (*frame, shot.image.clone(), sharp));
    if watch.seen.len() < WAIT {
        return;
    }
    for lasts in 1..=LASTS {
        let blurred = blurred(&watch, lasts);
        watch.most = watch.most.max(blurred.len());
        if blurred.len() >= TILES && watch.found < 12 {
            watch.found += 1;
            report(&watch, lasts, &blurred);
            // The end of this one is no other one.
            watch.seen.drain(..lasts);
            break;
        }
    }
    watch.seen.pop_front();
}

/// The squares that are blurred in all of the next pictures, `lasts` of them, but not in the one after.
fn blurred(watch: &Watch, lasts: usize) -> Vec<usize> {
    let [before, after] = [0, lasts + 1].map(|it| &watch.seen[it].2);
    let between = (1..=lasts).map(|it| &watch.seen[it].2);
    if before.len() != after.len() || between.clone().any(|it| it.len() != before.len()) {
        return Vec::new();
    }
    let is_blurred = |&at: &usize| {
        let usual = before[at].min(after[at]);
        usual > SHARP && between.clone().all(|it| it[at] < KEPT * usual)
    };
    (0..before.len()).filter(is_blurred).collect()
}

fn report(watch: &Watch, lasts: usize, blurred: &[usize]) {
    let across = watch.seen[1].1.width() as usize / TILE;
    let at = watch.seen[1].0;
    let places: Vec<_> = blurred.iter().map(|it| (it % across, it / across)).collect();
    let time = watch.since.elapsed().as_secs_f32();
    info!("FLASH in frame {at}, {lasts} pictures long, told at {time:.2} s, squares {places:?}");
    for (frame, told) in watch.told.iter().filter(|it| it.0.abs_diff(at) <= 8) {
        for it in told {
            info!("FLASH   {frame}: {it}");
        }
    }
    for (name, picture) in [("1-before", 0), ("2-flash", 1), ("3-after", lasts + 1)] {
        let path = watch.folder.join(format!("frame-{at}-{name}.png"));
        match watch.seen[picture].1.clone().try_into_dynamic() {
            Ok(picture) => _ = picture.to_rgb8().save(path).inspect_err(|it| warn!("{it}")),
            Err(why) => warn!("{why}"),
        }
    }
}

fn tell(watch: &mut Watch, what: String) {
    if let Some((_, told)) = watch.told.back_mut() {
        told.push(what);
    }
}

fn tell_assets(
    mut watch: ResMut<Watch>,
    mut images: MessageReader<AssetEvent<Image>>,
    mut plain: MessageReader<AssetEvent<StandardMaterial>>,
    mut finished: MessageReader<AssetEvent<Finished>>,
    (pictures, papers, mossy): (
        Res<Assets<Image>>,
        Res<Assets<StandardMaterial>>,
        Res<Assets<Finished>>,
    ),
    assets: Res<AssetServer>,
) {
    let path = |id: AssetId<Image>| assets.get_path(id).map(|it| it.to_string());
    for event in images.read() {
        if let AssetEvent::Added { id } | AssetEvent::Modified { id } = event {
            let size = pictures.get(*id).map(|it| {
                (it.width(), it.texture_descriptor.mip_level_count, it.data.is_some())
            });
            tell(&mut watch, format!("image {event:?} {:?} {size:?}", path(*id)));
        }
    }
    for event in plain.read() {
        if let AssetEvent::Added { id } | AssetEvent::Modified { id } = event {
            let of = papers.get(*id).and_then(|it| it.base_color_texture.as_ref());
            tell(&mut watch, format!("plain {event:?} {:?}", of.and_then(|it| path(it.id()))));
        }
    }
    for event in finished.read() {
        if let AssetEvent::Added { id } | AssetEvent::Modified { id } = event {
            let of = mossy.get(*id).and_then(|it| it.base.base_color_texture.as_ref());
            tell(&mut watch, format!("mossy {event:?} {:?}", of.and_then(|it| path(it.id()))));
        }
    }
}

type News = Or<(Changed<Mesh3d>, Changed<ViewVisibility>, Changed<VisibilityRange>, Changed<Visibility>)>;

fn tell_things(
    mut watch: ResMut<Watch>,
    eye: Query<&GlobalTransform, Eye>,
    details: Query<
        (Entity, &Detail, &ChildOf, &GlobalTransform, Ref<Mesh3d>, Ref<ViewVisibility>, Ref<Visibility>),
        News,
    >,
    looks: Query<&Look>,
    others: Query<(Entity, &Name, &ViewVisibility), (Without<Detail>, With<Mesh3d>, Changed<ViewVisibility>)>,
    dressed: Query<(&Look, &GlobalTransform), Added<Dressed>>,
) {
    let Some(eye) = eye.iter().next().map(GlobalTransform::translation) else { return };
    for (it, detail, parent, at, mesh, seen, shown) in &details {
        let away = at.translation().distance(eye);
        if away < NEAR {
            let look = looks.get(parent.parent()).ok();
            let changed = (mesh.is_changed(), seen.is_changed(), shown.is_changed());
            let shows = seen.get();
            tell(&mut watch, format!(
                "thing {it} {look:?} detail {} at {away:.0} m, sees {shows}, mesh, sight, shown {changed:?}",
                detail.0
            ));
        }
    }
    for (it, name, seen) in &others {
        if name.as_str().starts_with("Far town") {
            tell(&mut watch, format!("far {it} {name} sees {}", seen.get()));
        }
    }
    for (look, at) in &dressed {
        let away = at.translation().distance(eye);
        tell(&mut watch, format!("dressed {look:?} at {away:.0} m"));
    }
}
