use crate::prelude::*;
use bevy::prelude::*;
use parry2d::bounding_volume::Aabb;
use std::{num::NonZeroU32, sync::Arc};

#[derive(EntityEvent, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionStart {
    #[event_target]
    pub entity: Entity,
    pub other: Entity,
    pub collision_layers: CollisionLayers,
    pub other_collision_layers: CollisionLayers,
}

#[derive(EntityEvent, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionEnd {
    #[event_target]
    pub entity: Entity,
    pub other: Entity,
    pub collision_layers: CollisionLayers,
    pub other_collision_layers: CollisionLayers,
}

#[derive(Component, Debug, Clone)]
#[require(CollisionLayers::all(), Transform)]
pub struct Collider {
    pub(super) cache: Option<ColliderCache>,
    shape: SharedShape,
    scale: Vec2,
    bvh_leaf_index: Option<u32>,
    scaled_shape_subdivision: Option<NonZeroU32>,
}

impl Collider {
    pub fn new(shape: SharedShape) -> Self {
        Self {
            cache: None,
            shape,
            scale: Vec2::ONE,
            scaled_shape_subdivision: None,
            bvh_leaf_index: None,
        }
    }

    pub fn set_shape(&mut self, shape: SharedShape) {
        if !Arc::ptr_eq(&self.shape.0, &shape.0) {
            self.shape = shape;
            self.cache = None;
        }
    }

    pub fn shape(&self) -> &SharedShape {
        &self.shape
    }

    pub fn with_scaled_shape_subdivision(mut self, num_subdivisions: Option<NonZeroU32>) -> Self {
        self.scaled_shape_subdivision = num_subdivisions;
        self
    }

    pub fn set_scaled_shape_subdivision(&mut self, num_subdivisions: Option<NonZeroU32>) {
        self.scaled_shape_subdivision = num_subdivisions;
    }

    pub fn scaled_shape_subdivision(&self) -> Option<NonZeroU32> {
        self.scaled_shape_subdivision
    }

    pub(super) fn set_bvh_leaf_index(&mut self, bvh_leaf_index: Option<u32>) {
        self.bvh_leaf_index = bvh_leaf_index;
    }

    pub fn bvh_leaf_index(&self) -> Option<u32> {
        self.bvh_leaf_index
    }

    pub(super) fn update_cache(
        &mut self,
        global_transform: &GlobalTransform,
        default_num_subdivisions: NonZeroU32,
    ) -> &mut ColliderCache {
        let global_translation = global_transform.translation();
        let global_rotation = global_transform.rotation();
        let global_rotation_z = global_rotation.to_euler(EulerRot::XYZ).2;
        let global_scale = global_transform.scale();
        let pose = Pose2::new(global_translation.xy(), global_rotation_z);

        self.set_scale(global_scale.xy());

        if let Some(cache) = &mut self.cache {
            cache.pose = pose;
            cache.aabb = cache.scaled_local_aabb.transform_by(&pose);
        }

        self.cache.get_or_insert_with(|| {
            let scaled_shape = if self.scale == Vec2::ONE {
                self.shape.clone()
            } else {
                let num_subdivisions = self
                    .scaled_shape_subdivision
                    .unwrap_or(default_num_subdivisions);
                self.shape
                    .scale_dyn(self.scale, num_subdivisions.get())
                    .map(|s| SharedShape(s.into()))
                    .unwrap_or_else(|| self.shape.clone())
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

    fn set_scale(&mut self, scale: Vec2) {
        fn snap(value: f32) -> f32 {
            const PRECISION: f32 = 1e4;
            (value * PRECISION).round() / PRECISION
        }

        let snapped_scale = Vec2::new(snap(scale.x), snap(scale.y));
        if self.scale == scale {
            return;
        }

        self.scale = snapped_scale;
        self.cache = None;
    }
}

#[derive(Debug, Clone)]
pub(super) struct ColliderCache {
    pub scaled_shape: SharedShape,
    pub scaled_local_aabb: Aabb,
    pub pose: Pose2,
    pub aabb: Aabb,
}
