//! The fare that a client holds up. `money_plate.rs` shows the money of the player, and
//! `town_view.rs` the kiosk.

use bevy::prelude::*;

use crate::{
    client::Client,
    rides::Travels,
    runaway_view::{Fare, Looks, coin_beside},
};

/// Shows the fares.
pub struct PurseViewPlugin;

impl Plugin for PurseViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (give_fares, show_fares));
    }
}

fn give_fares(
    mut commands: Commands,
    looks: Res<Looks>,
    clients: Query<Entity, (With<Client>, Added<Travels>)>,
) {
    for client in &clients {
        commands
            .entity(client)
            .insert_if_new(Visibility::default())
            .with_child(coin_beside(&looks));
    }
}

/// A client who is there holds the fare up until the bike stops.
fn show_fares(
    clients: Query<(&Travels, &Children)>,
    mut fares: Query<&mut Visibility, With<Fare>>,
) {
    for (travels, children) in &clients {
        let shown = if travels.has_arrived() { Visibility::Inherited } else { Visibility::Hidden };
        for child in children {
            if let Ok(mut visibility) = fares.get_mut(*child) {
                visibility.set_if_neq(shown);
            }
        }
    }
}
