use crate::prelude::*;
use bevy::{
    ecs::entity::{Entities, EntityIndex},
    prelude::*,
};
use parry2d::{
    partitioning::{Bvh, BvhWorkspace},
    query::{ShapeIntersection, intersection_test},
};
use std::num::NonZeroU32;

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

// Documentation from parry2d:
//
// NOTE PERF: change detection doesn’t make a huge difference in 2D (it can
//            occasionally even make it slower!) Once we support a static/dynamic tree
//            instead of a single tree, we might want to fully disable change detection
//            in 2D.
const CHANGE_DETECTION_ENABLED: bool = false;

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
        Query<&mut ColliderData>,
        Query<
            (
                Entity,
                Option<&mut ColliderData>,
                Option<&Collider>,
                Option<Ref<CollisionLayers>>,
                Option<&GlobalTransform>,
            ),
            Or<(
                Changed<ColliderData>,
                Changed<Collider>,
                Changed<CollisionLayers>,
                Changed<GlobalTransform>,
            )>,
        >,
        Query<(Entity, &ColliderData)>,
        Query<
            (&mut ColliderData, Option<&CollisionLayers>),
            (With<Collider>, With<GlobalTransform>),
        >,
    )>,
    mut optimization_frames: Local<usize>,
    mut intersection_candidates: Local<Vec<IntersectionCheck>>,
    mut commands: Commands,
) {
    let mut did_changes = false;

    let CollisionWorld {
        ref mut bvh_workspace,
        ref mut bvh,
        optimize_incremental,
        ..
    } = *collision_world;

    let mut collider_params_p0 = collider_params.p0();
    for entity in removed_colliders.read() {
        did_changes = true;
        if let Ok(mut collider_data) = collider_params_p0.get_mut(entity) {
            collider_data.leaf_index = None;
            for other in collider_data.collisions.drain() {
                intersection_candidates.push(IntersectionCheck::Outdated((entity, other)));
            }
        };
        bvh.remove(entity.index_u32());
    }

    for (entity, mut collider_data, collider, collision_layers, global_transform) in
        collider_params.p1()
    {
        let leaf_index = entity.index_u32();
        if let Some(collider_data) = &mut collider_data
            && let Some(collider) = collider
            && let Some(global_transform) = global_transform
        {
            did_changes = true;

            let cache = collider_data.update_cache(
                collider,
                global_transform,
                settings.scaled_shape_subdivision,
            );

            let insert = collision_layers.map(|cl| cl.is_any()).unwrap_or_default();

            if insert {
                bvh.insert_or_update_partially(cache.aabb, leaf_index, 0.0);
                collider_data.leaf_index = Some(leaf_index);
            } else {
                collider_data.leaf_index = None;
                for other in collider_data.collisions.drain() {
                    intersection_candidates.push(IntersectionCheck::Outdated((entity, other)));
                }
                bvh.remove(leaf_index);
            }
        } else if bvh.leaf_node(leaf_index).is_none() {
            did_changes = true;
            if let Some(mut collider_data) = collider_data {
                collider_data.leaf_index = None;
                for other in collider_data.collisions.drain() {
                    intersection_candidates.push(IntersectionCheck::Outdated((entity, other)));
                }
            };
            bvh.remove(leaf_index);
        }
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

    for (entity, collider_data) in collider_params.p2() {
        for other in &collider_data.collisions {
            intersection_candidates.push(IntersectionCheck::Outdated((entity, *other)));
        }
    }

    bvh.traverse_bvtt_single_tree::<CHANGE_DETECTION_ENABLED>(
        bvh_workspace,
        &mut |leaf_index_1, leaf_index_2| {
            let Some(entity_index_1) = EntityIndex::from_raw_u32(leaf_index_1) else {
                return;
            };
            let Some(entity_index_2) = EntityIndex::from_raw_u32(leaf_index_2) else {
                return;
            };
            let entity_1 = entities.resolve_from_index(entity_index_1);
            let entity_2 = entities.resolve_from_index(entity_index_2);
            intersection_candidates.push(IntersectionCheck::New((entity_1, entity_2)));
        },
    );

    let mut collider_params_p3 = collider_params.p3();
    for intersection_check in intersection_candidates.drain(..) {
        match intersection_check {
            IntersectionCheck::New((entity_1, entity_2)) => {
                let Ok(
                    [
                        (mut collider_data_1, Some(collision_layers_1)),
                        (mut collider_data_2, Some(collision_layers_2)),
                    ],
                ) = collider_params_p3.get_many_mut([entity_1, entity_2])
                else {
                    continue;
                };

                let can_intersect_1_to_2 = collision_layers_1.interacts_with(*collision_layers_2);
                let can_intersect_2_to_1 = collision_layers_2.interacts_with(*collision_layers_1);
                if !can_intersect_1_to_2 && !can_intersect_2_to_1 {
                    continue;
                }

                let collider_data_1_contains_2 = collider_data_1.collisions.contains(&entity_2);
                let collider_data_2_contains_1 = collider_data_2.collisions.contains(&entity_1);

                let mut intersecting = collider_data_1_contains_2 || collider_data_2_contains_1;

                if !intersecting
                    && let Some(cache_1) = collider_data_1.cache()
                    && let Some(cache_2) = collider_data_2.cache()
                {
                    intersecting = intersection_test(
                        &cache_1.pose,
                        cache_1.scaled_shape.as_ref(),
                        &cache_2.pose,
                        cache_2.scaled_shape.as_ref(),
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
                    if can_intersect_1_to_2 && !collider_data_1_contains_2 {
                        collider_data_1.collisions.insert(entity_2);
                        commands.trigger(CollisionStart {
                            entity: entity_1,
                            other: entity_2,
                            collision_layers: *collision_layers_1,
                            other_collision_layers: *collision_layers_2,
                        });
                    }
                    if can_intersect_2_to_1 && !collider_data_2_contains_1 {
                        collider_data_2.collisions.insert(entity_1);
                        commands.trigger(CollisionStart {
                            entity: entity_2,
                            other: entity_1,
                            collision_layers: *collision_layers_2,
                            other_collision_layers: *collision_layers_1,
                        });
                    }
                }
            }

            IntersectionCheck::Outdated((entity_1, entity_2)) => {
                let mut intersecting = false;

                if let Ok((cd_1, Some(cl_1))) = collider_params_p3.get(entity_1)
                    && let Some(cache_1) = cd_1.cache()
                    && let Ok((cd_2, Some(cl_2))) = collider_params_p3.get(entity_2)
                    && let Some(cache_2) = cd_2.cache()
                {
                    let can_intersect_1_to_2 = cl_1.interacts_with(*cl_2);
                    let can_intersect_2_to_1 = cl_2.interacts_with(*cl_1);

                    intersecting = (can_intersect_1_to_2 || can_intersect_2_to_1)
                        && intersection_test(
                            &cache_1.pose,
                            cache_1.scaled_shape.as_ref(),
                            &cache_2.pose,
                            cache_2.scaled_shape.as_ref(),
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
                    if let Ok((mut cd_1, cl_1)) = collider_params_p3.get_mut(entity_1)
                        && cd_1.collisions.remove(&entity_2)
                    {
                        let collision_layers = cl_1.copied().unwrap_or_else(CollisionLayers::none);
                        let other_collision_layers = collider_params_p3
                            .get(entity_2)
                            .ok()
                            .and_then(|(_, cl)| cl)
                            .copied();
                        commands.trigger(CollisionEnd {
                            entity: entity_1,
                            other: entity_2,
                            collision_layers,
                            other_collision_layers,
                        });
                    }
                    if let Ok((mut cd_2, cl_2)) = collider_params_p3.get_mut(entity_2)
                        && cd_2.collisions.remove(&entity_1)
                    {
                        let collision_layers = cl_2.copied().unwrap_or_else(CollisionLayers::none);
                        let other_collision_layers = collider_params_p3
                            .get(entity_1)
                            .ok()
                            .and_then(|(_, cl)| cl)
                            .copied();
                        commands.trigger(CollisionEnd {
                            entity: entity_2,
                            other: entity_1,
                            collision_layers,
                            other_collision_layers,
                        });
                    }
                }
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

enum IntersectionCheck {
    New((Entity, Entity)),
    Outdated((Entity, Entity)),
}
