use super::{prelude::*, util::entity_to_user_data};
use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};
use std::any::type_name;

/// On [`Component`] insert the [`Collider::user_data`] is set to track their entity and the
/// [`Transform`] is set to the [`Collider::position`].
/// The [`Transform`] component of an entity with this component is always set to the [`Collider`]
/// [`Pose`] in the [`RapierSystems::SyncBevy`] system set.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform)]
#[component(on_insert, on_discard)]
pub struct RapierCollider {
    pub handle: ColliderHandle,
    /// The [`Transform::translation`] z is set to this value.
    /// The other parts of the [`Transform`] come from the [`Collider::position`].
    pub z_index: f32,
    pub remove_on_discard: bool,
}

impl RapierCollider {
    fn on_insert(mut world: DeferredWorld, cx: HookContext) {
        let Some((ch, z_index)) = world
            .get::<Self>(cx.entity)
            .map(|ch| (ch.handle, ch.z_index))
        else {
            return;
        };
        let mut physics_world = world.resource_mut::<RapierPhysicsWorld>();
        let user_data = entity_to_user_data(cx.entity);
        let mut c_position = Pose::IDENTITY;
        if let Some(c) = physics_world.colliders.get_mut(ch) {
            c.user_data = user_data;
            c_position = *c.position();
        };
        if let Some(mut transform) = world.get_mut::<Transform>(cx.entity) {
            *transform = pose_to_transform(&c_position, z_index);
        }
    }

    fn on_discard(mut world: DeferredWorld, cx: HookContext) {
        let Some((ch, remove_on_discard)) = world
            .get::<Self>(cx.entity)
            .map(|ch| (ch.handle, ch.remove_on_discard))
        else {
            return;
        };
        if remove_on_discard {
            let mut physics_world = world.resource_mut::<RapierPhysicsWorld>();
            if physics_world.remove_collider(ch).is_none() {
                error!("Entity contained invalid {}.", type_name::<Self>());
            }
        }
    }
}
