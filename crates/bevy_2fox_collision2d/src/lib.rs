use crate::prelude::*;
use bevy::{
    ecs::entity::{Entities, EntityIndex},
    prelude::*,
};
use parry2d::{
    partitioning::{Bvh, BvhWorkspace},
    query::{ShapeIntersection, intersection_test},
};
use std::{mem, num::NonZeroU32};

pub use parry2d;

pub mod collider;
pub mod layer;
#[cfg(feature = "render_collider")]
pub mod render_collider;
pub mod world;

pub mod prelude {
    pub use super::{CollisionPlugin, collider::*, layer::*, world::*};
    pub use bevy::math::{IVec2, Vec2};
    pub use parry2d::{
        math::{Pose2, Rot2},
        shape::SharedShape,
    };

    #[cfg(feature = "render_collider")]
    pub use super::render_collider::*;
}

#[derive(SystemSet, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollisionSystems;

pub struct CollisionPlugin {
    pub optimize_incremental: usize,
    pub scaled_shape_subdivision: NonZeroU32,
}

impl Default for CollisionPlugin {
    fn default() -> Self {
        Self {
            optimize_incremental: 4,
            scaled_shape_subdivision: NonZeroU32::new(10).unwrap(),
        }
    }
}

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CollisionSettings {
            scaled_shape_subdivision: self.scaled_shape_subdivision,
        })
        .insert_resource(CollisionWorld {
            bvh_workspace: BvhWorkspace::default(),
            bvh: Bvh::default(),
            optimize_incremental: self.optimize_incremental,
        })
        .add_systems(
            FixedPostUpdate,
            (sync_collider_global_transforms, update)
                .chain()
                .in_set(CollisionSystems),
        );
    }
}

#[allow(clippy::type_complexity)]
fn sync_collider_global_transforms(
    colliders: Query<
        (Entity, &mut GlobalTransform),
        (With<Collider>, With<CollisionLayers>, With<Transform>),
    >,
    child_ofs: Query<&ChildOf>,
    changed_transforms: Query<(), Changed<Transform>>,
    transform_helper: TransformHelper,
) {
    for (entity, mut global_transform) in colliders {
        let mut update = changed_transforms.contains(entity);

        if !update {
            for ancestor in child_ofs.iter_ancestors(entity) {
                update |= changed_transforms.contains(ancestor);
                if update {
                    break;
                }
            }
        }

        if update
            && let Ok(computed_global_transform) = transform_helper.compute_global_transform(entity)
        {
            *global_transform = computed_global_transform;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(
    entities: &Entities,
    mut collision_world: ResMut<CollisionWorld>,
    settings: Res<CollisionSettings>,
    mut removed_colliders: RemovedComponents<Collider>,
    mut collider_params: ParamSet<(
        Query<
            (
                Entity,
                &mut ColliderData,
                &Collider,
                Ref<CollisionLayers>,
                &GlobalTransform,
            ),
            Or<(
                Changed<ColliderData>,
                Changed<Collider>,
                Changed<CollisionLayers>,
                Changed<GlobalTransform>,
            )>,
        >,
        Query<&mut ColliderData, With<CollisionLayers>>,
    )>,
    collision_layer_query: Query<(Entity, &CollisionLayers), With<Collider>>,
    mut optimization_frames: Local<usize>,
    mut commands: Commands,
) {
    let mut did_changes = false;

    let CollisionWorld {
        ref mut bvh_workspace,
        ref mut bvh,
        optimize_incremental,
        ..
    } = *collision_world;

    for entity in removed_colliders.read() {
        bvh.remove(entity.index_u32());
        did_changes = true;
    }

    for (entity, mut collider_data, collider, collision_layers, global_transform) in
        collider_params.p0()
    {
        if collision_layers.is_none() {
            if collision_layers.is_changed() {
                let leaf_index = entity.index_u32();
                let exists_in_bvh = bvh.leaf_node(leaf_index).is_some();
                if exists_in_bvh {
                    bvh.remove(leaf_index);
                    did_changes = true;
                }
            }
            continue;
        }

        let cache = collider_data.update_cache(
            collider,
            global_transform,
            settings.scaled_shape_subdivision,
        );
        let leaf_index = entity.index_u32();
        bvh.insert(cache.aabb, leaf_index);
        collider_data.bvh_leaf_index = Some(leaf_index);

        did_changes = true;
    }

    if !did_changes {
        return;
    }

    *optimization_frames += 1;

    bvh.refit(bvh_workspace);

    if *optimization_frames >= optimize_incremental {
        if optimize_incremental > 0 {
            bvh.optimize_incremental(bvh_workspace);
        }
        *optimization_frames = 0;
    }

    let mut collider_data_query = collider_params.p1();

    for (entity, collision_layers) in collision_layer_query {
        let Ok(mut collider_data) = collider_data_query.get_mut(entity) else {
            continue;
        };
        if collider_data.cache().is_none() || collider_data.collisions.is_empty() {
            continue;
        }

        let mut collisions = mem::take(&mut collider_data.collisions);

        collisions.retain(|other| {
            let other_collision_layers = collision_layer_query.get(*other).map(|(_, cl)| *cl).ok();

            let mut intersecting = false;

            let can_intersect = other_collision_layers
                .map(|other_cl| collision_layers.interacts_with(other_cl))
                .unwrap_or_default();
            if can_intersect
                && !intersecting
                && let Ok(other_collider_data) = collider_data_query.get(*other)
                && let Some(other_cache) = other_collider_data.cache()
            {
                let collider_data = collider_data_query.get(entity).unwrap();
                let cache = collider_data.cache().unwrap();

                intersecting = intersection_test(
                    &cache.pose,
                    cache.scaled_shape.as_ref(),
                    &other_cache.pose,
                    other_cache.scaled_shape.as_ref(),
                )
                .map(|shape_intersection| {
                    let ShapeIntersection {
                        intersecting,
                        subshape1: _,
                        subshape2: _,
                    } = shape_intersection;

                    intersecting
                })
                .unwrap_or_default();
            }

            if !intersecting {
                commands.trigger(CollisionEnd {
                    entity,
                    other: *other,
                    collision_layers: *collision_layers,
                    other_collision_layers,
                });

                if can_intersect {
                    let other_can_intersect = other_collision_layers
                        .map(|other_cl| other_cl.interacts_with(*collision_layers))
                        .unwrap_or_default();
                    if other_can_intersect
                        && let Ok(mut other_collider_data) = collider_data_query.get_mut(*other)
                        && other_collider_data.collisions.remove(&entity)
                    {
                        commands.trigger(CollisionEnd {
                            entity: *other,
                            other: entity,
                            collision_layers: other_collision_layers.unwrap(),
                            other_collision_layers: Some(*collision_layers),
                        });
                    }
                }
            }

            intersecting
        });

        let mut collider_data = collider_data_query.get_mut(entity).unwrap();
        collider_data.collisions = collisions;
    }

    for (entity, collision_layers) in collision_layer_query {
        if collision_layers.filters.is_empty() {
            continue;
        }
        let aabb = {
            let Ok(collider_data) = collider_data_query.get(entity) else {
                continue;
            };
            let Some(cache) = collider_data.cache() else {
                continue;
            };

            cache.aabb
        };

        for leaf_id in bvh.intersect_aabb(&aabb) {
            let Some(entity_index) = EntityIndex::from_raw_u32(leaf_id) else {
                continue;
            };
            let other = entities.resolve_from_index(entity_index);
            let Ok((_, other_collision_layers)) = collision_layer_query.get(other) else {
                continue;
            };
            if !collision_layers.interacts_with(*other_collision_layers) {
                continue;
            }

            let collider_data = collider_data_query.get(entity).unwrap();
            if collider_data.collisions.contains(&other) {
                continue;
            }

            let Ok(other_collider_data) = collider_data_query.get(other) else {
                continue;
            };

            let mut intersecting = other_collider_data.collisions.contains(&entity);

            if !intersecting {
                let Some(other_cache) = other_collider_data.cache() else {
                    continue;
                };

                let cache = collider_data.cache().unwrap();

                intersecting = intersection_test(
                    &cache.pose,
                    cache.scaled_shape.as_ref(),
                    &other_cache.pose,
                    other_cache.scaled_shape.as_ref(),
                )
                .map(|shape_intersection| {
                    let ShapeIntersection {
                        intersecting,
                        subshape1: _,
                        subshape2: _,
                    } = shape_intersection;

                    intersecting
                })
                .unwrap_or_default();
            }

            if intersecting {
                let mut collider_data = collider_data_query.get_mut(entity).unwrap();
                collider_data.collisions.insert(other);
                commands.trigger(CollisionStart {
                    entity,
                    other,
                    collision_layers: *collision_layers,
                    other_collision_layers: *other_collision_layers,
                });
            }
        }
    }
}

#[derive(Resource)]
pub struct CollisionSettings {
    scaled_shape_subdivision: NonZeroU32,
}

impl CollisionSettings {
    pub fn scaled_shape_subdivision(&self) -> NonZeroU32 {
        self.scaled_shape_subdivision
    }
}
