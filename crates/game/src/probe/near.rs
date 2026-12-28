//! The whole models of near things get a material of their own, so that they are drawn first.

use bevy::{platform::collections::HashMap, prelude::*};

use crate::{finish::Finished, town_view::Detail};

pub struct NearPlugin;

impl Plugin for NearPlugin {
    fn build(&self, app: &mut App) {
        if !super::without("near") {
            app.add_systems(PostUpdate, (first::<StandardMaterial>, first::<Finished>));
        }
    }
}

trait Biased: Asset + Clone {
    fn base(&mut self) -> &mut StandardMaterial;
}

impl Biased for StandardMaterial {
    fn base(&mut self) -> &mut StandardMaterial {
        self
    }
}

impl Biased for Finished {
    fn base(&mut self) -> &mut StandardMaterial {
        &mut self.base
    }
}

fn first<M: Biased + bevy::pbr::Material>(
    mut papers: ResMut<Assets<M>>,
    mut copies: Local<HashMap<AssetId<M>, Handle<M>>>,
    mut new: Query<(&Detail, &mut MeshMaterial3d<M>), Added<MeshMaterial3d<M>>>,
) {
    for (detail, mut paper) in &mut new {
        if detail.0 != 0 {
            continue;
        }
        let id = paper.0.id();
        if let Some(copy) = copies.get(&id) {
            paper.0 = copy.clone();
        } else if let Some(mut copy) = papers.get(id).cloned() {
            copy.base().depth_bias = 1.0;
            let copy = papers.add(copy);
            copies.insert(id, copy.clone());
            paper.0 = copy;
        }
    }
}
