//! The buildings that have a detailed model for strong computers. `benskin-assets` builds them from
//! shapes: see "The buildings built from shapes" in its `docs/reference/recipes.md`.

use bevy::prelude::Transform;

use super::{Look, Part, Reach, Worn};
use benskin_sim::{map::BuildingKind, quality::Level};

mod tables;

use tables::{BESIDE, DETAILED, OFF_A_TERRACE, ON_THE_HILL, STREET, TOGETHER};

/// How far their foundation reaches below the ground, in metres. Their models start at its foot.
const FOUNDATION: f32 = 0.9;

/// The models of the stalls, by the number of their look.
const STALLS: [&str; 2] = ["building-stall-food", "building-stall-cloth"];

/// From how far the detailed models show. Beyond the first distance, a pixel is as wide as what the
/// light copy leaves out.
pub(super) const REACH: Reach = Reach { whole: 45.0, middle: 880.0 };
/// The same first distance on the Medium level, which draws near its limit of triangles beside a row of
/// detailed houses.
pub(super) const WHOLE_ON_MEDIUM: f32 = 36.0;

impl Look {
    /// The detailed model of a building in place of its plain one, on the level that shows it at every
    /// distance. Nobody sees a building change while they come closer.
    pub(super) fn detailed_on(self, level: Level) -> Self {
        if level != Level::Full {
            return match (self, self.plain().parts().as_slice()) {
                // It flies off a bike.
                (Self::ObjectInDetail(_), [Part::Model(name, _)]) => Self::Ware(name),
                _ => self.plain(),
            };
        }
        match self {
            Self::Building(kind, edition) if self.in_detail().is_some() => {
                Self::Detailed(kind, edition)
            }
            Self::Beside(kind) if self.in_detail().is_some() => Self::BesideInDetail(kind),
            Self::Object(kind) if self.in_detail().is_some() => Self::ObjectInDetail(kind),
            Self::Quay(part) if self.in_detail().is_some() => Self::QuayInDetail(part),
            Self::Ware(model) => overturned(model).unwrap_or(self),
            _ => self,
        }
    }

    /// The detailed model of a building or of the things beside one, and where it stands.
    pub(super) fn in_detail(self) -> Option<Worn> {
        let (kind, edition) = match self {
            Self::Building(kind, edition) | Self::Detailed(kind, edition) => (kind, edition),
            Self::Beside(kind) | Self::BesideInDetail(kind) => {
                let (_, files) = BESIDE.into_iter().find(|it| it.0 == kind)?;
                return Some(Worn { files, place: Transform::IDENTITY });
            }
            Self::Object(kind) | Self::ObjectInDetail(kind) => {
                let (_, files) = STREET.into_iter().find(|it| it.0 == kind)?;
                return Some(Worn { files, place: Transform::IDENTITY });
            }
            Self::Quay(_) | Self::QuayInDetail(_) => return self.instead_of_its_picture(),
            Self::OffATerrace(_) => return detailed(&self.parts(), &OFF_A_TERRACE),
            _ => return None,
        };
        if kind == BuildingKind::HillHouse {
            let files = *ON_THE_HILL.get(usize::from(edition))?;
            return Some(Worn { files, place: Transform::from_xyz(0.0, -FOUNDATION, 0.0) });
        }
        let whole = TOGETHER.into_iter().find(|it| (it.0, it.1) == (kind, edition));
        whole
            .map(|it| Worn { files: it.2, place: Transform::IDENTITY })
            .or_else(|| detailed(&self.parts(), &DETAILED))
            .or_else(|| self.instead_of_its_picture())
    }

    /// The detailed model of something whose plain one wears a picture of its own, such as a ministry.
    fn instead_of_its_picture(self) -> Option<Worn> {
        let [plain] = <[Worn; 1]>::try_from(self.plain().textured()).ok()?;
        in_place_of(plain.files[0], plain.place, &DETAILED)
    }

    /// What a hit sends off the terrace of a bar.
    pub(crate) fn off_a_terrace() -> impl Iterator<Item = Self> {
        OFF_A_TERRACE.into_iter().map(|names| Self::OffATerrace(names[0]))
    }

    /// The model whose large picture is in a file of its own, beside it.
    pub(crate) fn large_picture(self) -> Option<&'static str> {
        // What stands on a terrace is small and keeps its only picture inside its model.
        let is_small = matches!(self, Self::OffATerrace(_));
        if is_small || self == self.plain() { None } else { Some(self.in_detail()?.files[0]) }
    }

    /// The look that this one shows in detail, or the look itself.
    pub(crate) fn plain(self) -> Self {
        match self {
            Self::Detailed(kind, edition) => Self::Building(kind, edition),
            Self::BesideInDetail(kind) => Self::Beside(kind),
            Self::ObjectInDetail(kind) => Self::Object(kind),
            Self::QuayInDetail(part) => Self::Quay(part),
            Self::OffATerrace(part) => Self::Ware(part),
            _ => self,
        }
    }
}

/// A stall that a bike has overturned looks as it did while it stood.
fn overturned(model: &str) -> Option<Look> {
    STALLS
        .iter()
        .zip(0..)
        .find(|it| *it.0 == model)
        .map(|it| Look::Detailed(BuildingKind::Stall, it.1))
}

/// The detailed model of something that is made of a single one, at the place of the plain one.
fn detailed(parts: &[Part], models: &[[&'static str; 3]]) -> Option<Worn> {
    let [Part::Model(plain, place)] = parts else { return None };
    in_place_of(plain, *place, models)
}

fn in_place_of(plain: &str, place: Transform, models: &[[&'static str; 3]]) -> Option<Worn> {
    let [_, whole, light] = *models.iter().find(|names| names[0] == plain)?;
    Some(Worn { files: [whole, light], place })
}

#[cfg(test)]
mod tests {
    use benskin_sim::{breakage::is_loose, clutter::Clutter, map::ObjectKind};

    use super::*;
    use crate::town_look::QuayLook;

    const SHOP: Look = Look::Building(BuildingKind::Shop, 1);

    #[test]
    fn only_the_highest_level_shows_a_detailed_building() {
        assert_eq!(SHOP.on(Level::Full), Look::Detailed(BuildingKind::Shop, 1));
        assert_eq!(SHOP.on(Level::Full).plain(), SHOP);
        for level in [Level::Least, Level::Light, Level::Medium, Level::Strong] {
            assert_eq!(SHOP.on(level), SHOP);
        }
    }

    #[test]
    fn a_detailed_building_stands_where_the_plain_one_does() {
        let [Part::Model(_, plain)] = SHOP.parts()[..] else { panic!("a shop is one model") };
        assert_eq!(SHOP.on(Level::Full).textured()[0].place, plain);
    }

    #[test]
    fn a_detailed_model_stands_where_the_one_with_a_picture_does() {
        let ministry = Look::Building(BuildingKind::MinistrySlab, 1);
        let looks = [ministry, Look::Quay(QuayLook::Wall), Look::Quay(QuayLook::Ship)];
        for look in looks {
            let fine = look.on(Level::Full);
            assert_ne!(fine, look);
            assert_eq!(fine.plain(), look);
            assert_eq!(fine.textured()[0].place, look.textured()[0].place);
            assert_eq!(fine.size(), look.size());
            assert_eq!(look.on(Level::Strong), look);
        }
    }

    #[test]
    fn a_detailed_model_is_gone_where_the_plain_one_is() {
        for look in Look::all() {
            let fine = look.on(Level::Full);
            assert_eq!(fine.last_seen(Level::Full), look.last_seen(Level::Full), "{look:?}");
            if look.is_textured() {
                let [near, far] = [fine, look].map(|it| it.reach(Level::Full).middle);
                assert!(near <= far, "{look:?} shows its light copy up to {near} m, not {far} m");
            }
        }
    }

    #[test]
    fn things_beside_a_house_are_detailed_on_the_highest_level() {
        let sand = Look::Beside(Clutter::Sand);
        assert_eq!(sand.on(Level::Full), Look::BesideInDetail(Clutter::Sand));
        assert_eq!(sand.on(Level::Full).plain(), sand);
        assert_eq!(sand.on(Level::Strong), sand);
        assert_eq!(sand.on(Level::Full).last_seen(Level::Full), sand.last_seen(Level::Full));
    }

    #[test]
    fn a_cone_that_flies_off_keeps_its_look() {
        for kind in ObjectKind::ALL.into_iter().filter(|&kind| is_loose(kind)) {
            let (flies, stands) = (Look::ObjectInDetail(kind), Look::Object(kind));
            assert_eq!(flies.on(Level::Full), stands.on(Level::Full));
            assert!(matches!(flies.on(Level::Strong), Look::Ware(_)), "{kind:?}");
        }
    }

    #[test]
    fn an_overturned_stall_keeps_its_look() {
        for (model, edition) in STALLS.into_iter().zip(0..) {
            let standing = Look::Building(BuildingKind::Stall, edition);
            assert_eq!(Look::Ware(model).on(Level::Full), standing.on(Level::Full));
            assert_eq!(Look::Ware(model).on(Level::Strong), Look::Ware(model));
        }
        assert_eq!(Look::Ware("prop-drum").on(Level::Full), Look::Ware("prop-drum"));
    }

    #[test]
    fn what_flies_off_a_terrace_keeps_its_look() {
        for edition in 0..2 {
            for part in Look::Building(BuildingKind::Terrace, edition).parts() {
                let Part::Model(name, _) = part else { panic!("a terrace is made of models") };
                let look = Look::OffATerrace(name);
                assert!(look.on(Level::Full).in_detail().is_some(), "{name} turns plain");
                assert_eq!(look.on(Level::Strong), Look::Ware(name));
                let [detailed, plain] = [look, look.plain()].map(|it| it.reach(Level::Full).middle);
                assert_eq!(detailed, plain, "{name} shows from too far");
            }
        }
    }

    #[test]
    fn every_detailed_model_shows_in_the_game() {
        let shown: Vec<_> = Look::all().filter_map(Look::in_detail).collect();
        for [plain, whole, _] in DETAILED {
            assert!(shown.iter().any(|it| it.files[0] == whole), "no building shows {plain}");
        }
        for [whole, _] in ON_THE_HILL {
            assert!(shown.iter().any(|it| it.files[0] == whole), "no house shows {whole}");
        }
        for (kind, [whole, _]) in BESIDE {
            assert!(shown.iter().any(|it| it.files[0] == whole), "no {kind:?} shows {whole}");
        }
        for (kind, [whole, _]) in STREET {
            assert!(shown.iter().any(|it| it.files[0] == whole), "no {kind:?} shows {whole}");
        }
        for (kind, edition, [whole, _]) in TOGETHER {
            assert!(
                shown.iter().any(|it| it.files[0] == whole),
                "no {kind:?} {edition} shows {whole}"
            );
        }
    }
}
