use super::prelude::*;
use bevy::prelude::*;
use std::sync::mpsc;

#[derive(EntityEvent, Debug, Copy, Clone)]
pub struct RapierCollisionEvent {
    #[event_target]
    pub entity: Entity,
    pub other: Option<Entity>,
    pub event: CollisionEvent,
}

#[derive(Deref, DerefMut)]
pub struct RapierCollisionEventSender(pub mpsc::Sender<CollisionEvent>);

impl EventHandler for RapierCollisionEventSender {
    fn handle_collision_event(
        &self,
        _bodies: &RigidBodySet,
        _colliders: &ColliderSet,
        event: CollisionEvent,
        _contact_pair: Option<&ContactPair>,
    ) {
        let _ = self.send(event);
    }

    fn handle_contact_force_event(
        &self,
        _dt: f32,
        _bodies: &RigidBodySet,
        _colliders: &ColliderSet,
        _contact_pair: &ContactPair,
        _total_force_magnitude: f32,
    ) {
    }

    fn handle_soft_body_tear_event(&self, _soft_bodies: &SoftBodySet, _event: &SoftBodyTearEvent) {}
}
