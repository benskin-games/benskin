//! The colours of the paint of parked vehicles. Each one is another texture for the same mesh, so it
//! costs no triangle. `town_view.rs` shows the vehicles, and paints their far looks.

use std::collections::HashMap;

use benskin_sim::map::VehicleKind;
use bevy::prelude::*;

use crate::{
    town::{Edition, Parked},
    town_view::{Detail, Dressed},
};

/// Another colour for a vehicle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Coat {
    /// Its texture: `models/<file>.png`.
    file: &'static str,
    /// The colour of the body from far, and that of the cover of a load.
    body: Color,
    cover: Option<Color>,
}

const fn coat(file: &'static str, body: [u8; 3]) -> Coat {
    Coat { file, body: Color::srgb_u8(body[0], body[1], body[2]), cover: None }
}

const fn covered(file: &'static str, body: [u8; 3], cover: [u8; 3]) -> Coat {
    Coat { cover: Some(Color::srgb_u8(cover[0], cover[1], cover[2])), ..coat(file, body) }
}

/// The coats of each kind, beside the paint of its model. Taxis are yellow here: blue, green and red
/// ones belong to towns of Congo. The bus stands alone, so it needs one paint only.
fn coats(kind: VehicleKind) -> &'static [Coat] {
    match kind {
        VehicleKind::Taxi => &[TAXI_WORN],
        VehicleKind::Car => &CARS,
        VehicleKind::Suv => &SUVS,
        VehicleKind::Minibus => &MINIBUSES,
        VehicleKind::Truck => &TRUCKS,
        VehicleKind::Bus => &[],
        VehicleKind::Hatchback => &HATCHBACKS,
        VehicleKind::Pickup => &PICKUPS,
        VehicleKind::StationWagon => &STATION_WAGONS,
        VehicleKind::Tricycle => &TRICYCLES,
        VehicleKind::SandTricycle => &[SAND_TRICYCLE_RED],
        VehicleKind::GoodsTricycle => &[GOODS_TRICYCLE_GREEN],
        VehicleKind::Keke => &[KEKE_WORN],
        VehicleKind::DumpTruck => &DUMP_TRUCKS,
        VehicleKind::Tanker => &TANKERS,
    }
}

const TAXI_WORN: Coat = coat("prop-taxi-worn-small", [0xcf, 0xa3, 0x46]);
const CARS: [Coat; 4] = [
    coat("prop-car-blue-small", [0x3d, 0x67, 0xa4]),
    coat("prop-car-cream-small", [0xeb, 0xdf, 0xc9]),
    coat("prop-car-green-small", [0x49, 0x7e, 0x40]),
    coat("prop-car-red-small", [0xc5, 0x40, 0x33]),
];
const SUVS: [Coat; 3] = [
    coat("prop-suv-cream-small", [0xeb, 0xdf, 0xc9]),
    coat("prop-suv-green-small", [0x49, 0x7e, 0x40]),
    coat("prop-suv-grey-small", [0x94, 0xa2, 0xa8]),
];
const MINIBUSES: [Coat; 4] = [
    coat("prop-minibus-ambulance-small", [0xea, 0xdf, 0xc8]),
    coat("prop-minibus-blue-small", [0xea, 0xde, 0xc8]),
    coat("prop-minibus-worn-small", [0xe9, 0xdd, 0xc6]),
    coat("prop-minibus-yellow-small", [0xe5, 0xb5, 0x35]),
];
const TRUCKS: [Coat; 3] = [
    covered("prop-truck-blue-small", [0x3d, 0x67, 0xa4], [0x40, 0x7d, 0x3a]),
    covered("prop-truck-red-small", [0xc5, 0x40, 0x33], [0x30, 0x62, 0xa8]),
    covered("prop-truck-yellow-small", [0xe5, 0xb5, 0x35], [0xea, 0xdf, 0xc8]),
];
const HATCHBACKS: [Coat; 3] = [
    coat("prop-hatchback-blue-small", [0x3d, 0x67, 0xa4]),
    coat("prop-hatchback-cream-small", [0xeb, 0xdf, 0xc9]),
    coat("prop-hatchback-green-small", [0x49, 0x7e, 0x40]),
];
const PICKUPS: [Coat; 3] = [
    coat("prop-pickup-cream-small", [0xeb, 0xdf, 0xc9]),
    coat("prop-pickup-green-small", [0x49, 0x7e, 0x40]),
    coat("prop-pickup-red-small", [0xc5, 0x40, 0x33]),
];
const STATION_WAGONS: [Coat; 3] = [
    coat("prop-station-wagon-blue-small", [0x3d, 0x67, 0xa4]),
    coat("prop-station-wagon-green-small", [0x49, 0x7e, 0x40]),
    coat("prop-station-wagon-yellow-small", [0xe5, 0xb5, 0x35]),
];
const TRICYCLES: [Coat; 3] = [
    coat("prop-tricycle-blue-small", [0x3d, 0x67, 0xa4]),
    coat("prop-tricycle-green-small", [0x49, 0x7e, 0x40]),
    coat("prop-tricycle-yellow-small", [0xe5, 0xb5, 0x35]),
];
const SAND_TRICYCLE_RED: Coat = coat("prop-tricycle-sand-red-small", [0xc5, 0x40, 0x33]);
const GOODS_TRICYCLE_GREEN: Coat = coat("prop-tricycle-goods-green-small", [0x49, 0x7e, 0x40]);
const KEKE_WORN: Coat = coat("prop-keke-worn-small", [0xcf, 0xa3, 0x46]);
const SAND_TRUCK: Coat = coat("prop-dump-truck-sand-small", [0xeb, 0xdf, 0xc9]);
/// Half of them carry sand from the river, and the others the red earth of the quarry.
const DUMP_TRUCKS: [Coat; 3] =
    [coat("prop-dump-truck-blue-small", [0x3d, 0x67, 0xa4]), SAND_TRUCK, SAND_TRUCK];
/// Few of these stand on the map, so each has one more paint only.
const TANKERS: [Coat; 1] = [coat("prop-tanker-blue-small", [0xea, 0xde, 0xc8])];

/// The coat that this number picks. Without one, the vehicle keeps the paint of its model.
#[must_use]
pub(crate) fn coat_of(kind: VehicleKind, variant: u8) -> Option<&'static Coat> {
    let coats = coats(kind);
    let paints = coats.len() + 1;
    (usize::from(variant) % paints).checked_sub(1).and_then(|number| coats.get(number))
}

impl Coat {
    /// Gives this colour to the boxes that stand in for a vehicle from far. The first one is its body,
    /// and its windows keep their colour.
    pub(crate) fn paint(&self, boxes: &mut [(Vec3, Vec3, Option<Color>)]) {
        let body = boxes.first().and_then(|it| it.2);
        if let (Some(cover), Some(load)) = (self.cover, boxes.last_mut()) {
            load.2 = Some(cover);
        }
        for (.., color) in boxes.iter_mut().filter(|it| it.2 == body) {
            *color = Some(self.body);
        }
    }
}

/// Paints the vehicles that stand beside the roads.
pub struct CoatsPlugin;

impl Plugin for CoatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Paints>().add_systems(Update, paint);
    }
}

/// The textures and the materials of the coats that something wears.
#[derive(Resource, Default)]
struct Paints {
    textures: HashMap<&'static str, Handle<Image>>,
    materials: HashMap<&'static str, Handle<StandardMaterial>>,
}

/// A vehicle that has its colour.
#[derive(Component)]
pub(crate) struct Painted;

type Waits = (With<Dressed>, Without<Painted>);

/// Once a vehicle shows its model and the texture of its coat is there, gives it that coat. Until
/// then, and when the file is missing, it keeps the paint of its model.
fn paint(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut paints: ResMut<Paints>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    waiting: Query<(Entity, &Parked, &Edition, &Children), Waits>,
    mut details: Query<(&Detail, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (vehicle, kind, edition, children) in &waiting {
        let Some(Coat { file, .. }) = coat_of(kind.0, edition.0) else {
            commands.entity(vehicle).insert(Painted);
            continue;
        };
        let texture = paints
            .textures
            .entry(file)
            .or_insert_with(|| assets.load(format!("models/{file}.png")))
            .clone();
        let state = assets.load_state(&texture);
        if state.is_failed() {
            error!(
                "cannot load models/{file}.png: vehicles keep their first colour. Install the game again, or restore the file from git."
            );
            commands.entity(vehicle).insert(Painted);
        }
        if !state.is_loaded() {
            continue;
        }
        for &child in children {
            // The far look has plain colours in its corners.
            let Ok((Detail(0 | 1), mut shown)) = details.get_mut(child) else { continue };
            let coat = paints.materials.entry(file).or_insert_with(|| {
                let first = materials.get(&shown.0).cloned().unwrap_or_default();
                materials
                    .add(StandardMaterial { base_color_texture: Some(texture.clone()), ..first })
            });
            shown.0 = coat.clone();
        }
        commands.entity(vehicle).insert(Painted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{street, town_look::Look};

    #[test]
    fn every_coat_has_its_texture() {
        let models = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models");
        for coat in VehicleKind::ALL.into_iter().flat_map(coats) {
            let path = format!("{models}/{}.png", coat.file);
            assert!(std::fs::metadata(&path).is_ok(), "{path} is missing");
        }
    }

    #[test]
    fn every_number_gives_a_paint_and_every_paint_has_a_number() {
        for kind in VehicleKind::ALL {
            let found = |number| coat_of(kind, number);
            assert!((0..=u8::MAX).any(|it| found(it).is_none()), "{kind:?}");
            for coat in coats(kind) {
                assert!((0..=u8::MAX).any(|it| found(it) == Some(coat)), "{kind:?}: {coat:?}");
            }
        }
    }

    #[test]
    fn a_coat_paints_the_body_and_not_the_windows() {
        let mut boxes = Look::Vehicle(VehicleKind::Car).frame();
        let windows = boxes[2].2;
        CARS[0].paint(&mut boxes);
        let colours: Vec<_> = boxes.iter().map(|it| it.2).collect();
        assert_eq!(colours, [Some(CARS[0].body), Some(CARS[0].body), windows]);
        let mut boxes = Look::Vehicle(VehicleKind::Truck).frame();
        TRUCKS[0].paint(&mut boxes);
        let colours: Vec<_> = boxes.iter().map(|it| it.2).collect();
        assert_eq!(colours, [Some(TRUCKS[0].body), Some(TRUCKS[0].body), TRUCKS[0].cover]);
    }

    #[test]
    fn the_streets_show_many_paints() {
        let vehicles = street::map().vehicles();
        let mut paints: Vec<_> = vehicles
            .iter()
            .map(|it| (it.kind as u8, coat_of(it.kind, it.variant).map_or("", |it| it.file)))
            .collect();
        paints.sort_unstable();
        paints.dedup();
        assert!(paints.len() >= 12, "{paints:?}");
    }
}
