use crate::prelude::*;
use bevy::{ecs::entity::EntityHashSet, prelude::*};
use bitflags::bitflags;
use parry2d::bounding_volume::Aabb;
use std::{num::NonZeroU32, sync::Arc};

#[derive(Component, Debug, Clone)]
#[require(
    ColliderData,
    CollisionLayers::all(),
    CollisionEvents::empty(),
    Transform
)]
pub struct Collider {
    pub shape: SharedShape,
    pub scaled_shape_subdivision: Option<NonZeroU32>,
}

impl Collider {
    pub fn new(shape: SharedShape) -> Self {
        Self {
            shape,
            scaled_shape_subdivision: None,
        }
    }
}

bitflags! {
    #[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CollisionEvents: u8 {
        const START  = 1 << 0;
        const END    = 1 << 1;
    }
}

/// Only triggered if the [`Entity`] has the [`CollisionEvents`] [`Component`] and
/// [`CollisionEvents::START`] flag is set.
#[derive(EntityEvent, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionStart {
    #[event_target]
    pub entity: Entity,
    pub other: Entity,
}

/// Only triggered if the [`Entity`] has the [`CollisionEvents`] [`Component`] and
/// [`CollisionEvents::END`] flag is set.
#[derive(EntityEvent, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionEnd {
    #[event_target]
    pub entity: Entity,
    pub other: Entity,
}

#[derive(Component, Debug, Clone)]
pub struct ColliderData {
    cache: Option<ColliderCache>,
    pub(super) collisions: EntityHashSet,
    shape: Option<SharedShape>,
    scale: Vec2,
    pub(super) leaf_index: Option<u32>,
    scaled_shape_subdivision: Option<NonZeroU32>,
    pub(super) unchanged_in_bvh: bool,
}

impl Default for ColliderData {
    fn default() -> Self {
        Self {
            cache: None,
            collisions: EntityHashSet::default(),
            shape: None,
            scale: Vec2::ONE,
            leaf_index: None,
            scaled_shape_subdivision: None,
            unchanged_in_bvh: false,
        }
    }
}

impl ColliderData {
    pub fn cache(&self) -> Option<&ColliderCache> {
        self.cache.as_ref()
    }

    pub fn collisions(&self) -> &EntityHashSet {
        &self.collisions
    }

    pub fn leaf_index(&self) -> Option<u32> {
        self.leaf_index
    }

    pub fn unchanged_in_bvh(&self) -> bool {
        self.unchanged_in_bvh
    }

    pub fn update_cache(
        &mut self,
        collider: &Collider,
        global_transform: &GlobalTransform,
        default_num_subdivisions: NonZeroU32,
    ) -> &ColliderCache {
        fn snap(value: f32) -> f32 {
            const PRECISION: f32 = 1e4;
            (value * PRECISION).round() / PRECISION
        }

        let global_translation = global_transform.translation();
        let global_rotation = global_transform.rotation();
        let global_rotation_z = global_rotation.to_euler(EulerRot::XYZ).2;
        let global_scale = global_transform.scale();
        let pose = Pose2::new(global_translation.xy(), global_rotation_z);

        if let Some(shape) = &self.shape
            && !Arc::ptr_eq(&shape.0, &collider.shape.0)
        {
            self.shape = Some(collider.shape.clone());
            self.cache = None;
        }

        let snapped_scale = Vec2::new(snap(global_scale.x), snap(global_scale.y));
        if self.scale != snapped_scale {
            self.scale = snapped_scale;
            self.cache = None;
        }

        if self.scaled_shape_subdivision != collider.scaled_shape_subdivision {
            self.scaled_shape_subdivision = collider.scaled_shape_subdivision;
            if self.scale != Vec2::ONE {
                self.cache = None;
            }
        }

        if let Some(cache) = &mut self.cache {
            cache.pose = pose;
            cache.aabb = cache.scaled_local_aabb.transform_by(&pose);
        }

        self.cache.get_or_insert_with(|| {
            let scaled_shape = if self.scale == Vec2::ONE {
                collider.shape.clone()
            } else {
                let num_subdivisions = self
                    .scaled_shape_subdivision
                    .unwrap_or(default_num_subdivisions);
                collider
                    .shape
                    .scale_dyn(self.scale, num_subdivisions.get())
                    .map(|s| SharedShape(s.into()))
                    .unwrap_or_else(|| collider.shape.clone())
            };
            let scaled_local_aabb = scaled_shape.compute_local_aabb();
            let aabb = scaled_local_aabb.transform_by(&pose);

            ColliderCache {
                scaled_shape,
                scaled_local_aabb,
                pose,
                aabb,
            }
        })
    }
}

#[derive(Debug, Clone)]
pub struct ColliderCache {
    pub scaled_shape: SharedShape,
    pub scaled_local_aabb: Aabb,
    pub pose: Pose2,
    pub aabb: Aabb,
}
