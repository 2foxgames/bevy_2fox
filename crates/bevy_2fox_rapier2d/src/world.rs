use super::prelude::*;
use bevy::prelude::*;

#[derive(Resource, Deref, DerefMut)]
pub struct RapierPhysicsWorld {
    #[deref]
    pub world: PhysicsWorld,
    pub physics_hooks: Box<dyn PhysicsHooks + Send + Sync + 'static>,
}

impl RapierPhysicsWorld {
    pub fn step(&mut self, collision_event_tx: &RapierCollisionEventSender) {
        self.world
            .step_with_events(&*self.physics_hooks, collision_event_tx);
    }
}
