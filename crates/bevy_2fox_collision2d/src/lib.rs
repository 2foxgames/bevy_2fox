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
    pub use super::{
        CollisionPlugin, CollisionSettings, CollisionSystems, collider::*, layer::*, world::*,
    };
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

/// This set exists in [`FixedPostUpdate`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollisionSystems {
    Prepare,
    UpdateAndTriggerEvents,
}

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
        .configure_sets(
            FixedPostUpdate,
            (
                CollisionSystems::Prepare,
                CollisionSystems::UpdateAndTriggerEvents,
            )
                .chain(),
        )
        .add_systems(
            FixedPostUpdate,
            (
                prepare.in_set(CollisionSystems::Prepare),
                update_and_trigger_events.in_set(CollisionSystems::UpdateAndTriggerEvents),
            )
                .chain(),
        );
    }
}

#[allow(clippy::type_complexity)]
fn prepare(
    colliders: Query<
        (
            Entity,
            &mut ColliderData,
            &mut GlobalTransform,
            Ref<Collider>,
            Ref<CollisionLayers>,
        ),
        With<Transform>,
    >,
    child_ofs: Query<&ChildOf>,
    changed_transforms: Query<(), Changed<Transform>>,
    transform_helper: TransformHelper,
) {
    for (entity, mut collider_data, mut global_transform, collider, collision_layers) in colliders {
        let mut update_global_transform = changed_transforms.contains(entity);

        if !update_global_transform {
            for ancestor in child_ofs.iter_ancestors(entity) {
                update_global_transform |= changed_transforms.contains(ancestor);
                if update_global_transform {
                    break;
                }
            }
        }

        if update_global_transform
            && let Ok(computed_global_transform) = transform_helper.compute_global_transform(entity)
        {
            *global_transform = computed_global_transform;
        }

        let unchanged_in_bvh =
            !update_global_transform && !collider.is_changed() && !collision_layers.is_changed();

        if unchanged_in_bvh != collider_data.unchanged_in_bvh {
            collider_data.unchanged_in_bvh = unchanged_in_bvh;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_and_trigger_events(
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
            (
                &mut ColliderData,
                Option<&CollisionLayers>,
                Option<&CollisionEvents>,
            ),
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
            collider_data.unchanged_in_bvh = false;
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
        let mut remove = true;

        if let Some(collider_data) = &mut collider_data
            && let Some(collider) = collider
            && let Some(global_transform) = global_transform
        {
            remove = collision_layers.is_none() && bvh.leaf_node(leaf_index).is_some();

            if !remove && !collider_data.unchanged_in_bvh() {
                did_changes = true;

                let cache = collider_data.update_cache(
                    collider,
                    global_transform,
                    settings.scaled_shape_subdivision,
                );

                bvh.insert_or_update_partially(cache.aabb, leaf_index, 0.0);
                collider_data.leaf_index = Some(leaf_index);
            }
        }

        if remove {
            did_changes = true;
            if let Some(mut collider_data) = collider_data {
                collider_data.leaf_index = None;
                collider_data.unchanged_in_bvh = false;
                for other in collider_data.collisions.drain() {
                    intersection_candidates.push(IntersectionCheck::Outdated((entity, other)));
                }
            }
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
        if !collider_data.unchanged_in_bvh() {
            for other in &collider_data.collisions {
                intersection_candidates.push(IntersectionCheck::Outdated((entity, *other)));
            }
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
                        (mut collider_data_1, Some(collision_layers_1), collision_events_1),
                        (mut collider_data_2, Some(collision_layers_2), collision_events_2),
                    ],
                ) = collider_params_p3.get_many_mut([entity_1, entity_2])
                else {
                    continue;
                };

                if collider_data_1.unchanged_in_bvh() && collider_data_2.unchanged_in_bvh() {
                    continue;
                }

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
                        if let Some(collision_events_1) = collision_events_1
                            && collision_events_1.contains(CollisionEvents::START)
                        {
                            commands.trigger(CollisionStart {
                                entity: entity_1,
                                other: entity_2,
                            });
                        }
                    }
                    if can_intersect_2_to_1 && !collider_data_2_contains_1 {
                        collider_data_2.collisions.insert(entity_1);
                        if let Some(collision_events_2) = collision_events_2
                            && collision_events_2.contains(CollisionEvents::START)
                        {
                            commands.trigger(CollisionStart {
                                entity: entity_2,
                                other: entity_1,
                            });
                        }
                    }
                }
            }

            IntersectionCheck::Outdated((entity_1, entity_2)) => {
                let mut intersecting = false;

                let cdl_1 = collider_params_p3.get(entity_1);
                let cdl_2 = collider_params_p3.get(entity_2);

                let collider_data_1_contains_2 = cdl_1
                    .map(|(cd, _, _)| cd.collisions.contains(&entity_2))
                    .unwrap_or_default();
                let collider_data_2_contains_1 = cdl_2
                    .map(|(cd, _, _)| cd.collisions.contains(&entity_1))
                    .unwrap_or_default();

                if (collider_data_1_contains_2 || collider_data_2_contains_1)
                    && let Ok((cd_1, Some(cl_1), _)) = cdl_1
                    && let Some(cache_1) = cd_1.cache()
                    && let Ok((cd_2, Some(cl_2), _)) = cdl_2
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
                    if collider_data_1_contains_2
                        && let Ok((mut cd_1, _, ce_1)) = collider_params_p3.get_mut(entity_1)
                    {
                        cd_1.collisions.remove(&entity_2);
                        if let Some(ce_1) = ce_1
                            && ce_1.contains(CollisionEvents::END)
                        {
                            commands.trigger(CollisionEnd {
                                entity: entity_1,
                                other: entity_2,
                            });
                        }
                    }
                    if collider_data_2_contains_1
                        && let Ok((mut cd_2, _, ce_2)) = collider_params_p3.get_mut(entity_2)
                    {
                        cd_2.collisions.remove(&entity_1);
                        if let Some(ce_2) = ce_2
                            && ce_2.contains(CollisionEvents::END)
                        {
                            commands.trigger(CollisionEnd {
                                entity: entity_2,
                                other: entity_1,
                            });
                        }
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
