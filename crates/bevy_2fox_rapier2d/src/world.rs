use super::{prelude::*, util::user_data_to_entity};
use bevy::{ecs::system::SystemParam, prelude::*};

#[derive(Resource, Deref, DerefMut)]
pub struct RapierPhysicsWorld {
    #[deref]
    pub world: PhysicsWorld,
    pub physics_hooks: Box<dyn PhysicsHooks + Send + Sync + 'static>,
}

impl RapierPhysicsWorld {
    pub fn step(&mut self, collision_event_tx: &dyn EventHandler) {
        self.world
            .step_with_events(&*self.physics_hooks, collision_event_tx);
    }

    pub fn entity_of_rigid_body(
        &self,
        context: &RapierPhysicsWorldContext,
        rigid_body: &RigidBody,
    ) -> Option<Entity> {
        let entity = user_data_to_entity(rigid_body.user_data)?;
        let rapier_rigid_body = context.bodies.get(entity).ok()?;
        self.entity_of_rigid_body_and_handle(context, rigid_body, rapier_rigid_body.handle)
    }

    pub fn entity_of_rigid_body_handle(
        &self,
        context: &RapierPhysicsWorldContext,
        handle: RigidBodyHandle,
    ) -> Option<Entity> {
        let rigid_body = self.world.bodies.get(handle)?;
        self.entity_of_rigid_body_and_handle(context, rigid_body, handle)
    }

    pub fn entity_of_rigid_body_and_handle(
        &self,
        context: &RapierPhysicsWorldContext,
        rigid_body: &RigidBody,
        handle: RigidBodyHandle,
    ) -> Option<Entity> {
        let entity = user_data_to_entity(rigid_body.user_data)?;
        let rigid_body_roundtrip_success = context
            .bodies
            .get(entity)
            .is_ok_and(|rc| rc.handle == handle);
        rigid_body_roundtrip_success.then_some(entity)
    }

    pub fn entity_of_collider(
        &self,
        context: &RapierPhysicsWorldContext,
        collider: &Collider,
    ) -> Option<Entity> {
        if let Some(entity) = user_data_to_entity(collider.user_data)
            && let Ok(rapier_collider) = context.colliders.get(entity)
        {
            self.entity_of_collider_and_handle(context, collider, rapier_collider.handle)
        } else {
            let parent = collider.parent()?;
            self.entity_of_rigid_body_handle(context, parent)
        }
    }

    pub fn entity_of_collider_handle(
        &self,
        context: &RapierPhysicsWorldContext,
        handle: ColliderHandle,
    ) -> Option<Entity> {
        let collider = self.world.colliders.get(handle)?;
        self.entity_of_collider_and_handle(context, collider, handle)
    }

    pub fn entity_of_collider_and_handle(
        &self,
        context: &RapierPhysicsWorldContext,
        collider: &Collider,
        handle: ColliderHandle,
    ) -> Option<Entity> {
        if let Some(entity) = user_data_to_entity(collider.user_data) {
            let collider_roundtrip_success = context
                .colliders
                .get(entity)
                .is_ok_and(|rc| rc.handle == handle);
            if collider_roundtrip_success {
                return Some(entity);
            }
        }
        let parent = collider.parent()?;
        self.entity_of_rigid_body_handle(context, parent)
    }
}

#[derive(SystemParam)]
pub struct RapierPhysicsWorldContext<'w, 's> {
    pub bodies: Query<'w, 's, &'static RapierRigidBody>,
    pub colliders: Query<'w, 's, &'static RapierCollider>,
}
