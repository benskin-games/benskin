//! The picture mode: the ride stops, and the player flies the camera around it and takes pictures.
//!
//! Everything that moves in the street follows the clock of the ride, so it all stands still. The
//! camera moves with the real time. It goes neither through a wall nor far from the ride, because
//! the street is only built around the bike.

use std::{io, path::PathBuf};

use avian3d::prelude::{
    Collider, RigidBody, Sensor, ShapeCastConfig, SpatialQuery, SpatialQueryFilter,
};
use benskin_sim::story::Language;
use bevy::{
    input::{
        mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
        touch::Touches,
    },
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    window::PrimaryWindow,
};

use crate::{
    ground::Shape,
    look::{Device, LookSettings, Pad, STICK_TURN, deadzone},
    settings::Spoken,
    settings_page::{
        Page, Press, Pressable, TEXT_FONT, button_node, in_language, pressed_at, riding, side,
    },
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// How fast the camera flies, and how fast while Shift is held, in metres per second.
const FLIES: f32 = 5.0;
const FLIES_SLOWLY: f32 = 1.0;
/// How fast the camera reaches that speed and stops again, per second.
const FLIGHT_STIFFNESS: f32 = 8.0;
/// Two fingers that cross the height of the screen move the camera this far, in metres.
const FINGERS_MOVE: f32 = 10.0;
/// How far the camera goes from where it was, in metres.
const FARTHEST: f32 = 25.0;
/// Room between the camera and the ground or a wall, in metres.
const ROOM: f32 = 0.3;
/// How far the camera looks up or down, in radians: straight up, it would have no top.
const STEEPEST: f32 = 1.5;
/// The narrowest and the widest vertical angle of the picture, in radians.
const NARROWEST: f32 = 0.15;
const WIDEST: f32 = 1.3;
/// How much one notch of the wheel zooms, and a held button in one second.
const NOTCH_ZOOMS: f32 = 0.1;
const BUTTON_ZOOMS: f32 = 1.0;
/// How far a wheel without notches scrolls for one of them, in pixels.
const NOTCH_PIXELS: f32 = 100.0;
/// A finger that moves less than this is a tap, in logical pixels.
const TAP: f32 = 8.0;
/// How long the game says where the picture is, in seconds.
const TOLD_SECONDS: f32 = 5.0;
/// A frame that took longer than this does not throw the camera away, in seconds.
const LONGEST_FRAME: f32 = 0.1;

/// Whether the player takes pictures now.
pub(crate) fn takes_pictures(page: Option<Res<Page>>) -> bool {
    page.is_some_and(|page| page.takes_pictures())
}

/// What the player asks in the picture mode, beside moving the camera.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PhotoAsk {
    Shoot,
    /// Hides the buttons, or shows them again.
    HideButtons,
}

/// Where the pictures go.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub enum Album {
    /// A folder on the computer.
    Folder(PathBuf),
    /// The browser downloads each picture.
    Browser,
    /// The game cannot save here: the player hides the buttons and uses the keys of the phone.
    Nowhere,
}

/// The album of this build.
#[must_use]
pub fn platform_album() -> Album {
    if cfg!(target_arch = "wasm32") {
        Album::Browser
    } else if cfg!(target_os = "android") {
        // The gallery only takes a picture through Java, which this app has none of.
        Album::Nowhere
    } else {
        pictures_folder().map_or(Album::Nowhere, |folder| Album::Folder(folder.join("Benskin")))
    }
}

/// The folder where the player's system keeps pictures.
fn pictures_folder() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?);
    // Linux gives this folder a name in the language of the player.
    let config =
        std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from);
    let named = std::fs::read_to_string(config.join("user-dirs.dirs"))
        .ok()
        .and_then(|text| named_folder(&text, &home));
    Some(named.unwrap_or_else(|| home.join("Pictures")))
}

/// Reads the folder of the pictures in `user-dirs.dirs`, such as `XDG_PICTURES_DIR="$HOME/Images"`.
fn named_folder(text: &str, home: &std::path::Path) -> Option<PathBuf> {
    let value = text.lines().find_map(|line| line.trim().strip_prefix("XDG_PICTURES_DIR="))?;
    let value = value.trim_matches('"');
    match value.strip_prefix("$HOME/") {
        Some(inside) => Some(home.join(inside)),
        None => value.starts_with('/').then(|| PathBuf::from(value)),
    }
}

/// The camera while the player flies it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Flight {
    /// Where the camera was when the ride stopped.
    from: Vec3,
    at: Vec3,
    /// In metres per second.
    speed: Vec3,
    /// To the left, in radians.
    yaw: f32,
    /// Up, in radians.
    pitch: f32,
    /// The vertical angle of the picture, in radians.
    field: f32,
}

impl Flight {
    fn new(camera: &Transform, field: f32) -> Self {
        let (yaw, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
        let at = camera.translation;
        Self { from: at, at, speed: Vec3::ZERO, yaw, pitch, field }
    }

    fn rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }

    /// Turns and zooms, and returns the way that the camera wants to go in this frame.
    fn steer(&mut self, wish: Wish, seconds: f32) -> Vec3 {
        self.yaw += wish.turn.x;
        self.pitch = (self.pitch + wish.turn.y).clamp(-STEEPEST, STEEPEST);
        self.field = (self.field * (-wish.zoom).exp()).clamp(NARROWEST, WIDEST);
        let ahead = self.rotation();
        // Up is up in the street, wherever the camera looks.
        let level = Vec3::new(wish.fly.x, 0.0, wish.fly.z);
        let speed = (ahead * level + Vec3::Y * wish.fly.y).clamp_length_max(1.0) * wish.speed;
        self.speed += (speed - self.speed) * (1.0 - (-FLIGHT_STIFFNESS * seconds).exp());
        self.speed * seconds + ahead * wish.drag
    }

    /// Goes there, but neither far away nor into the ground.
    fn go(&mut self, to: Vec3, ground: impl Fn(Vec3) -> f32) {
        let near = self.from + (to - self.from).clamp_length_max(FARTHEST);
        self.at = near.with_y(near.y.max(ground(near) + ROOM));
    }
}

/// What the player's hands ask the camera to do in one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Wish {
    /// To the left and up, in radians.
    turn: Vec2,
    /// To the right, up and back, each from -1 to 1.
    fly: Vec3,
    /// How fast, in metres per second.
    speed: f32,
    /// What two fingers pull, seen from the camera, in metres.
    drag: Vec3,
    /// More than 0 comes closer.
    zoom: f32,
}

/// The fingers and the mouse button that landed on the street, and not on a button.
#[derive(Resource, Debug, Default)]
struct Hands {
    fingers: Vec<u64>,
    mouse: bool,
    /// How far they moved since the first one landed, in logical pixels.
    moved: f32,
}

/// How the picture mode looks now.
#[derive(Resource, Debug, Default)]
struct Studio {
    /// The camera, from the first frame of a visit.
    flight: Option<Flight>,
    hides_buttons: bool,
    /// This frame is the picture, so nothing lies over it.
    shoots: bool,
    news: Option<News>,
    /// How long the news still shows, in seconds.
    told: f32,
}

impl Studio {
    fn tell(&mut self, news: News) {
        self.news = Some(news);
        self.told = TOLD_SECONDS;
    }
}

/// What became of the last picture.
#[derive(Debug, Clone, PartialEq, Eq)]
enum News {
    Saved(PathBuf),
    Downloaded,
    Failed,
}

impl News {
    fn words(&self, language: Language) -> String {
        let (french, english) = match self {
            Self::Saved(path) => {
                let start = in_language(language, "Photo enregistrée", "Picture saved");
                return format!("{start}\u{a0}: {}", path.display());
            }
            Self::Downloaded => ("Photo téléchargée", "Picture downloaded"),
            Self::Failed => {
                ("La photo n’a pas pu être enregistrée", "The picture could not be saved")
            }
        };
        in_language(language, french, english).into()
    }
}

/// How to move the camera with this device.
fn help(device: Device, language: Language) -> &'static str {
    let (french, english) = match device {
        Device::Touch => (
            "Un doigt\u{a0}: tourner. Deux doigts\u{a0}: bouger, approcher",
            "One finger: turn. Two fingers: move, come closer",
        ),
        Device::Keys => (
            "Glisser\u{a0}: tourner. Flèches\u{a0}: bouger. Espace, C\u{a0}: monter, descendre. Molette\u{a0}: zoom",
            "Drag: turn. Arrows: move. Space, C: up, down. Wheel: zoom",
        ),
        Device::Gamepad => (
            "Sticks\u{a0}: bouger, tourner. Gâchettes\u{a0}: monter, descendre. L1, R1\u{a0}: zoom",
            "Sticks: move, turn. Triggers: up, down. L1, R1: zoom",
        ),
    };
    in_language(language, french, english)
}

/// The button that stops the ride to take pictures.
#[derive(Component)]
struct Opener;
/// The buttons and the words at the bottom of the screen.
#[derive(Component)]
struct Bar;
/// The words that this text shows.
#[derive(Component, Debug, Clone, Copy)]
enum Words {
    Line,
    Shoot,
    Hide,
    Back,
}

/// Lets the player stop the ride and take pictures. It needs `SettingsPagePlugin`, which reads the
/// presses.
pub struct PhotoPlugin {
    album: Album,
}

impl PhotoPlugin {
    /// The plugin that saves the pictures in `album`.
    #[must_use]
    pub fn new(album: Album) -> Self {
        Self { album }
    }
}

impl Plugin for PhotoPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.album.clone())
            .init_resource::<Hands>()
            .init_resource::<Studio>()
            .add_systems(Startup, build)
            .add_systems(
                Update,
                (open_or_leave, (hold, fly).chain().run_if(takes_pictures), answer, show, write)
                    .chain(),
            );
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>, album: Res<Album>) {
    let text = |words, color| {
        let font = TextFont {
            font: assets.load(TEXT_FONT).into(),
            font_size: FontSize::Px(SMALL),
            ..default()
        };
        (words, Text::default(), font, TextColor(color), TextLayout::justify(Justify::Center))
    };
    let centered = Node {
        position_type: PositionType::Absolute,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    // A camera: a box with a lens, and the button on its top.
    commands.spawn((
        Opener,
        Press::OpenPhoto,
        Name::new("Picture button"),
        // Under the button of the settings.
        Node { top: px(64), ..button_node(px(44)) },
        BackgroundColor(CHARCOAL.with_alpha(0.7)),
        children![(
            Node {
                width: px(26),
                height: px(18),
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(4)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderColor::all(CREAM),
            children![
                (
                    Node {
                        width: px(8),
                        height: px(8),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(CREAM),
                ),
                (
                    Node { top: px(-6), width: px(10), height: px(3), ..centered.clone() },
                    BackgroundColor(CREAM),
                )
            ],
        )],
    ));

    let button = |press, words, ground, color| {
        let node = Node { padding: UiRect::axes(px(14), px(0)), ..button_node(Val::Auto) };
        (press, node, BackgroundColor(ground), children![text(words, color)])
    };
    let plate = CHARCOAL.with_alpha(PLATE);
    commands
        .spawn((
            Bar,
            Name::new("Picture mode"),
            Node {
                left: px(0),
                right: px(0),
                bottom: px(12),
                padding: UiRect::axes(px(12), px(0)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..centered
            },
            Visibility::Hidden,
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(2)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(plate),
                children![text(Words::Line, CREAM)],
            ));
            bar.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                row_gap: px(8),
                ..default()
            })
            .with_children(|row| {
                if *album != Album::Nowhere {
                    row.spawn(button(Press::Shoot, Words::Shoot, RIPE_PLANTAIN, CHARCOAL));
                }
                row.spawn(button(Press::HideButtons, Words::Hide, plate, CREAM));
                row.spawn(button(Press::Close, Words::Back, plate, CREAM));
            });
        });
}

/// Starts each visit with its buttons, and with no finger from the ride.
fn open_or_leave(
    page: Res<Page>,
    mut was: Local<bool>,
    mut hands: ResMut<Hands>,
    mut studio: ResMut<Studio>,
) {
    if *was != page.takes_pictures() {
        *was = page.takes_pictures();
        *hands = Hands::default();
        *studio = Studio::default();
    }
}

/// Follows the fingers and the mouse button that landed on the street. When the buttons are
/// hidden, a tap shows them again.
fn hold(
    touches: Res<Touches>,
    (buttons, motion): (Res<ButtonInput<MouseButton>>, Res<AccumulatedMouseMotion>),
    window: Single<&Window, With<PrimaryWindow>>,
    parts: Query<Pressable>,
    mut hands: ResMut<Hands>,
    mut studio: ResMut<Studio>,
) {
    let hands = &mut *hands;
    let free = |at| pressed_at(&parts, &window, at).is_none();
    let held = hands.mouse || !hands.fingers.is_empty();
    if !held {
        hands.moved = 0.0;
    }
    let landed = touches.iter_just_pressed().filter(|touch| free(touch.position()));
    hands.fingers.extend(landed.map(|touch| touch.id()));
    hands.fingers.retain(|id| touches.get_pressed(*id).is_some());
    if buttons.just_pressed(MouseButton::Left) {
        hands.mouse = window.cursor_position().is_some_and(free);
    }
    hands.mouse &= buttons.pressed(MouseButton::Left);
    let fingers = hands.fingers.iter().filter_map(|id| touches.get_pressed(*id));
    hands.moved += fingers.map(|touch| touch.delta().length()).sum::<f32>();
    if hands.mouse {
        hands.moved += motion.delta.length();
    }
    let holds = hands.mouse || !hands.fingers.is_empty();
    if held && !holds && hands.moved < TAP {
        studio.hides_buttons = false;
    }
}

/// What the fingers on the street ask: one turns the camera, and two move it.
fn wish_of_fingers(fingers: &[(Vec2, Vec2)], height: f32, field: f32) -> Wish {
    match fingers {
        [] => Wish::default(),
        // The street stays under the finger.
        [(before, now)] => Wish { turn: (*now - *before) * field / height, ..default() },
        [(before_a, a), (before_b, b), ..] => {
            let moved = ((*a - *before_a) + (*b - *before_b)) / 2.0;
            let apart = a.distance(*b) - before_a.distance(*before_b);
            let drag = Vec3::new(-moved.x, moved.y, -apart) * FINGERS_MOVE / height;
            Wish { drag, ..default() }
        }
    }
}

/// What the keys ask.
fn wish_of_keys(keys: &ButtonInput<KeyCode>, seconds: f32) -> Wish {
    use KeyCode::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Equal, KeyA, KeyC, KeyD, KeyS, KeyW, Minus,
        NumpadAdd, NumpadSubtract, ShiftLeft, Space,
    };
    let axis = |more: &[KeyCode], less: &[KeyCode]| {
        let held = |keys_of: &[KeyCode]| i8::from(keys.any_pressed(keys_of.iter().copied()));
        f32::from(held(more) - held(less))
    };
    Wish {
        fly: Vec3::new(
            axis(&[ArrowRight, KeyD], &[ArrowLeft, KeyA]),
            axis(&[Space], &[KeyC]),
            axis(&[ArrowDown, KeyS], &[ArrowUp, KeyW]),
        ),
        speed: if keys.pressed(ShiftLeft) { FLIES_SLOWLY } else { FLIES },
        zoom: axis(&[Equal, NumpadAdd], &[Minus, NumpadSubtract]) * BUTTON_ZOOMS * seconds,
        ..default()
    }
}

/// What a gamepad asks.
fn wish_of_pad(gamepad: &Gamepad, look: LookSettings, seconds: f32) -> Wish {
    let pad = Pad::read(gamepad);
    let held = |button| f32::from(i8::from(gamepad.pressed(button)));
    let (left, right) = (deadzone(pad.left_stick), deadzone(pad.right_stick));
    let up = if look.invert_vertical { -1.0 } else { 1.0 };
    // `Pad::controls` gives the triggers without their rest: the right one goes up.
    Wish {
        turn: Vec2::new(-right.x, right.y * up) * STICK_TURN * look.speed * seconds,
        fly: Vec3::new(left.x, pad.controls().throttle, -left.y),
        speed: FLIES,
        zoom: (held(GamepadButton::RightTrigger) - held(GamepadButton::LeftTrigger))
            * BUTTON_ZOOMS
            * seconds,
        ..default()
    }
}

/// The devices that move the camera.
type Hardware<'w> = (
    Res<'w, Touches>,
    Res<'w, ButtonInput<KeyCode>>,
    Res<'w, AccumulatedMouseMotion>,
    Res<'w, AccumulatedMouseScroll>,
);

/// Whatever stands. The camera passes through what moves, such as a rider.
type Walls<'w, 's> = Query<'w, 's, &'static RigidBody, Without<Sensor>>;

/// Moves the camera with the player's hands.
fn fly(
    (touches, keys, motion, scroll): Hardware,
    gamepads: Query<&Gamepad>,
    (hands, look, time): (Res<Hands>, Res<LookSettings>, Res<Time<Real>>),
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    (spatial, walls, ground): (SpatialQuery, Walls, Res<Shape>),
    (mut device, mut studio): (ResMut<Device>, ResMut<Studio>),
) {
    let (mut camera, mut projection) = camera.into_inner();
    let Projection::Perspective(lens) = &mut *projection else { return };
    // A visit starts where the ride left the camera.
    let flight = studio.flight.get_or_insert_with(|| Flight::new(&camera, lens.fov));
    let seconds = time.delta_secs().min(LONGEST_FRAME);
    let height = window.height().max(1.0);

    let fingers: Vec<_> = hands
        .fingers
        .iter()
        .filter_map(|id| touches.get_pressed(*id))
        .map(|touch| (touch.previous_position(), touch.position()))
        .collect();
    let mut by_hand = wish_of_keys(&keys, seconds);
    if hands.mouse {
        by_hand.turn = motion.delta * flight.field / height;
    }
    by_hand.zoom += NOTCH_ZOOMS
        * match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / NOTCH_PIXELS,
        };
    let idle = Wish { speed: by_hand.speed, ..default() };
    let pad = gamepads
        .iter()
        .map(|gamepad| wish_of_pad(gamepad, *look, seconds))
        .find(|wish| *wish != Wish { speed: FLIES, ..default() });
    let (wish, used) = if !fingers.is_empty() {
        (wish_of_fingers(&fingers, height, flight.field), Device::Touch)
    } else if by_hand != idle || hands.mouse {
        (by_hand, Device::Keys)
    } else if let Some(wish) = pad {
        (wish, Device::Gamepad)
    } else {
        (idle, *device)
    };
    device.set_if_neq(used);

    let way = flight.steer(wish, seconds);
    let to = past_the_walls(&spatial, &walls, flight.at, way);
    flight.go(to, |at| ground.0.height(at.x, at.z));
    let place = Transform::from_translation(flight.at).with_rotation(flight.rotation());
    camera.set_if_neq(place);
    if lens.fov != flight.field {
        lens.fov = flight.field;
    }
}

/// Where the camera arrives when it goes this way: along a wall, never through it.
fn past_the_walls(spatial: &SpatialQuery, walls: &Walls, from: Vec3, way: Vec3) -> Vec3 {
    let ball = Collider::sphere(ROOM);
    let filter = SpatialQueryFilter::default();
    let stands = |entity| walls.get(entity).is_ok_and(RigidBody::is_static);
    let (mut at, mut way) = (from, way);
    // Two walls make a corner, and the third time it stays there.
    for _ in 0..3 {
        let Ok((direction, length)) = Dir3::new_and_length(way) else { break };
        let config = ShapeCastConfig {
            // It already touches the wall that it slides along.
            ignore_origin_penetration: true,
            ..ShapeCastConfig::from_max_distance(length)
        };
        let hit = spatial.cast_shape_predicate(
            &ball,
            at,
            Quat::IDENTITY,
            direction,
            &config,
            &filter,
            &stands,
        );
        let Some(hit) = hit else { return at + way };
        at += *direction * (hit.distance - 0.01).max(0.0);
        let left = *direction * (length - hit.distance);
        way = left - hit.normal1 * left.dot(hit.normal1).min(0.0);
    }
    at
}

/// Takes the picture, or hides the buttons.
fn answer(
    mut commands: Commands,
    mut asks: MessageReader<PhotoAsk>,
    album: Res<Album>,
    time: Res<Time<Real>>,
    mut studio: ResMut<Studio>,
) {
    studio.shoots = false;
    studio.told -= time.delta_secs();
    if studio.told <= 0.0 {
        studio.news = None;
    }
    for ask in asks.read() {
        match ask {
            PhotoAsk::HideButtons => studio.hides_buttons = !studio.hides_buttons,
            PhotoAsk::Shoot if *album == Album::Nowhere => {}
            PhotoAsk::Shoot => studio.shoots = true,
        }
    }
    if studio.shoots {
        commands.spawn(Screenshot::primary_window()).observe(keep);
    }
}

/// Puts the picture in the album.
fn keep(shot: On<ScreenshotCaptured>, album: Res<Album>, mut studio: ResMut<Studio>) {
    let news = match &*album {
        Album::Folder(folder) => match save(folder, &shot.image) {
            Ok(path) => News::Saved(path),
            Err(error) => {
                warn!("the picture is not saved: {error}");
                News::Failed
            }
        },
        Album::Browser => {
            bevy::render::view::screenshot::save_to_disk("benskin.png")(shot);
            News::Downloaded
        }
        Album::Nowhere => return,
    };
    studio.tell(news);
}

/// Writes the picture under the next free number, and returns its path.
fn save(folder: &std::path::Path, image: &Image) -> io::Result<PathBuf> {
    // The alpha says nothing about a picture of the window.
    let picture = image.clone().try_into_dynamic().map_err(io::Error::other)?.to_rgb8();
    std::fs::create_dir_all(folder)?;
    for number in 1_u32.. {
        let path = folder.join(format!("benskin-{number:03}.png"));
        match std::fs::File::create_new(&path) {
            Ok(_) => {
                if let Err(error) = picture.save(&path) {
                    // An empty file would only puzzle the player.
                    let _ = std::fs::remove_file(&path);
                    return Err(io::Error::other(error));
                }
                return Ok(path);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("no number is free"))
}

type OnlyBar = (With<Bar>, Without<Opener>);

/// Shows the button during the ride, and the bar in the picture mode.
fn show(
    page: Res<Page>,
    studio: Res<Studio>,
    window: Single<&Window, With<PrimaryWindow>>,
    opener: Single<(&mut Node, &mut Visibility), With<Opener>>,
    mut bar: Single<&mut Visibility, OnlyBar>,
) {
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    bar.set_if_neq(seen(page.takes_pictures() && !studio.hides_buttons && !studio.shoots));
    let (mut node, mut visibility) = opener.into_inner();
    visibility.set_if_neq(seen(riding(Some(page))));
    let right = px(side(window.width()));
    if node.right != right {
        (node.position_type, node.right) = (PositionType::Absolute, right);
    }
}

fn write(
    (studio, device, spoken, album): (Res<Studio>, Res<Device>, Res<Spoken>, Res<Album>),
    mut texts: Query<(&Words, &mut Text)>,
) {
    let language = spoken.0;
    for (words, mut text) in &mut texts {
        let now = match (words, &studio.news) {
            (Words::Line, Some(news)) => news.words(language),
            (Words::Line, None) => help(*device, language).into(),
            (Words::Shoot, _) => in_language(language, "Prendre la photo", "Take picture").into(),
            (Words::Hide, _) if *album == Album::Nowhere => {
                in_language(language, "Cacher pour capturer l’écran", "Hide for a screenshot")
                    .into()
            }
            (Words::Hide, _) => in_language(language, "Cacher", "Hide").into(),
            (Words::Back, _) => in_language(language, "Jouer", "Play").into(),
        };
        if text.0 != now {
            text.0 = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::{
        asset::RenderAssetUsages,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };

    use super::*;

    fn flight() -> Flight {
        Flight::new(&Transform::from_xyz(0.0, 2.0, 8.0), 0.8)
    }

    #[test]
    fn the_camera_stays_near_the_ride_and_above_the_ground() {
        let mut flight = flight();
        flight.go(Vec3::new(0.0, 2.0, -500.0), |_| 0.0);
        assert!((flight.at.distance(flight.from) - FARTHEST).abs() < 1e-3);
        flight.go(Vec3::new(0.0, -9.0, 8.0), |_| 1.0);
        assert_eq!(flight.at.y, 1.0 + ROOM);
    }

    #[test]
    fn the_camera_never_turns_over_and_zooms_within_its_limits() {
        let mut flight = flight();
        flight.steer(Wish { turn: Vec2::Y * 9.0, zoom: 99.0, ..default() }, 0.1);
        assert_eq!((flight.pitch, flight.field), (STEEPEST, NARROWEST));
        flight.steer(Wish { turn: Vec2::Y * -9.0, zoom: -99.0, ..default() }, 0.1);
        assert_eq!((flight.pitch, flight.field), (-STEEPEST, WIDEST));
    }

    #[test]
    fn it_flies_where_it_looks_and_rises_straight_up() {
        let mut flight = flight();
        // Half a turn: ahead is now `+z`.
        flight.yaw = std::f32::consts::PI;
        let ahead = Wish { fly: Vec3::NEG_Z, speed: FLIES, ..default() };
        assert!(flight.steer(ahead, 0.1).z > 0.1);
        flight.speed = Vec3::ZERO;
        flight.pitch = -1.0;
        let way = flight.steer(Wish { fly: Vec3::Y, ..ahead }, 0.1);
        assert!(way.y > 0.1 && way.xz().length() < 1e-5, "{way}");
    }

    #[test]
    fn the_street_follows_the_fingers() {
        let at = Vec2::new(100.0, 100.0);
        let right = at + Vec2::X * 20.0;
        let one = wish_of_fingers(&[(at, right)], 400.0, 0.8);
        assert!(one.turn.x > 0.0 && one.drag == Vec3::ZERO, "{one:?}");
        let two = wish_of_fingers(&[(at, right), (right, right + Vec2::X * 20.0)], 400.0, 0.8);
        assert!(two.drag.x < 0.0 && two.drag.z == 0.0 && two.turn == Vec2::ZERO, "{two:?}");
        let apart = wish_of_fingers(&[(at, at), (right, right + Vec2::X * 20.0)], 400.0, 0.8);
        assert!(apart.drag.z < 0.0, "fingers that part come closer: {apart:?}");
    }

    #[test]
    fn linux_names_the_folder_of_the_pictures() {
        let home = std::path::Path::new("/home/awa");
        let named = |text| named_folder(text, home);
        assert_eq!(named("# x\nXDG_PICTURES_DIR=\"$HOME/Images\"\n"), Some(home.join("Images")));
        assert_eq!(named("XDG_PICTURES_DIR=\"/data/p\""), Some(PathBuf::from("/data/p")));
        assert_eq!(named("XDG_MUSIC_DIR=\"$HOME/Musique\""), None);
    }

    #[test]
    fn a_picture_never_replaces_another_one() {
        let folder = std::env::temp_dir().join(format!("benskin-photo-{}", std::process::id()));
        let size = Extent3d { width: 2, height: 2, depth_or_array_layers: 1 };
        let format = TextureFormat::Bgra8UnormSrgb;
        let usage = RenderAssetUsages::default();
        let image = Image::new_fill(size, TextureDimension::D2, &[0, 0, 255, 0], format, usage);
        let first = save(&folder, &image).unwrap();
        let second = save(&folder, &image).unwrap();
        assert_ne!(first, second);
        assert!(std::fs::metadata(first).unwrap().len() > 0);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn each_language_has_its_own_help_for_each_device() {
        for device in [Device::Touch, Device::Keys, Device::Gamepad] {
            assert_ne!(help(device, Language::Fr), help(device, Language::En));
        }
    }
}
