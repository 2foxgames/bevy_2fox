use super::prelude::*;
use bevy::prelude::*;

#[derive(Resource, Deref, DerefMut)]
pub struct RapierPhysicsWorld(pub(super) PhysicsWorld);
