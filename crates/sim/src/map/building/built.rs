//! One building, and where it stands.

use super::BuildingKind;
use crate::map::Lot;

/// A building, or goods as large as a box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Building {
    /// What it is.
    pub kind: BuildingKind,
    /// The ground it takes. Its first side follows the street.
    pub area: Lot,
    /// Its height.
    pub height: f32,
    /// Which way its front looks: towards its street.
    pub towards: (f32, f32),
    /// Tells it apart from the others of its kind, so that they need not all look the same.
    pub variant: u8,
}
