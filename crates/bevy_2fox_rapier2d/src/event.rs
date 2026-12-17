use super::prelude::*;
use bevy::prelude::*;
use std::sync::mpsc;

#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct RapierCollisionEvent {
    #[event_target]
    pub entity1: Entity,
    pub entity2: Option<Entity>,
    pub event: CollisionEvent,
}

#[derive(EntityEvent, Debug, Clone, Copy)]
pub struct RapierContactForceEvent {
    #[event_target]
    pub entity1: Entity,
    pub entity2: Option<Entity>,
    pub event: ContactForceEvent,
}

#[derive(Event, Deref, DerefMut, Debug, Clone)]
pub struct RapierSoftBodyTearEvent(pub SoftBodyTearEvent);

pub struct RapierEvents {
    pub channel_event_collector: ChannelEventCollector,
    pub collision_event_rx: mpsc::Receiver<CollisionEvent>,
    pub contact_force_event_rx: mpsc::Receiver<ContactForceEvent>,
    pub soft_body_tear_event_rx: mpsc::Receiver<SoftBodyTearEvent>,
}

impl Default for RapierEvents {
    fn default() -> Self {
        let (collision_event_tx, collision_event_rx) = mpsc::channel();
        let (contact_force_event_tx, contact_force_event_rx) = mpsc::channel();
        let (soft_body_tear_event_tx, soft_body_tear_event_rx) = mpsc::channel();
        let channel_event_collector = ChannelEventCollector::new(
            collision_event_tx,
            contact_force_event_tx,
            soft_body_tear_event_tx,
        );

        Self {
            channel_event_collector,
            collision_event_rx,
            contact_force_event_rx,
            soft_body_tear_event_rx,
        }
    }
}
