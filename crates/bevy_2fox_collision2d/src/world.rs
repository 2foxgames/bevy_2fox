use super::prelude::*;
use bevy::{
    ecs::{
        entity::{Entities, EntityIndex},
        system::SystemParam,
    },
    prelude::*,
};
use parry2d::partitioning::{Bvh, BvhWorkspace};

#[derive(Resource)]
pub struct CollisionWorld {
    pub(super) bvh_workspace: BvhWorkspace,
    pub(super) bvh: Bvh,
    pub(super) optimize_incremental: usize,
}

impl CollisionWorld {
    pub fn set_optimize_incremental(&mut self, optimize_incremental: usize) {
        self.optimize_incremental = optimize_incremental;
    }

    pub fn optimize_incremental(&self) -> usize {
        self.optimize_incremental
    }

    pub fn bvh(&self) -> &Bvh {
        &self.bvh
    }
}

/// Use this to map between [`Entity`] and `leaf_index`, [`Entity::index_u32`] is not safe.
/// Or get the leaf_index via [`ColliderData::leaf_index`].
#[derive(SystemParam)]
pub struct EntityLeafIndexHelper<'w, 's> {
    entities: &'w Entities,
    collider_data: Query<'w, 's, &'static ColliderData>,
}

impl<'w, 's> EntityLeafIndexHelper<'w, 's> {
    pub fn leaf_index_of(&self, entity: Entity) -> Option<u32> {
        let collider_data = self.collider_data.get(entity).ok()?;

        collider_data.leaf_index
    }

    pub fn entity_of(&self, leaf_index: u32) -> Option<Entity> {
        let entity_index = EntityIndex::from_raw_u32(leaf_index)?;
        let entity = self.entities.resolve_from_index(entity_index);
        let collider_data = self.collider_data.get(entity).ok()?;

        (collider_data.leaf_index == Some(leaf_index)).then_some(entity)
    }
}
