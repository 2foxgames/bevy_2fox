pub use rapier2d;

use bevy::{
    ecs::{intern::Interned, schedule::ScheduleLabel},
    prelude::*,
};
use prelude::*;
use std::mem;
use util::user_data_to_entity;

pub mod collider;
pub mod event;
#[cfg(feature = "debug_render")]
pub mod render;
pub mod rigid_body;
pub mod util;
pub mod world;

pub mod prelude {
    #[cfg(feature = "debug_render")]
    pub use super::render::*;
    pub use super::{
        RapierPlugin, RapierSystems, RapierUserSystems,
        collider::*,
        event::*,
        rigid_body::*,
        util::{pose_to_transform, transform_to_pose},
        world::*,
    };
    pub use bevy::prelude::Rot2 as BevyRot2;
    pub use rapier2d::prelude::{self::*, Rot2 as RapierRot2};
}

/// This set exists in [`RapierPlugin::schedule`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RapierSystems {
    Step,
    Sync,
}

/// This set exists in [`RapierPlugin::schedule`].
///
/// - [`RapierUserSystems::First`]
/// - [`RapierUserSystems::PreStep`]
/// - [`RapierSystems::Step`]
/// - [`RapierUserSystems::PostStep`]
/// - [`RapierSystems::Sync`]
/// - [`RapierUserSystems::Last`]
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RapierUserSystems {
    First,
    PreStep,
    PostStep,
    Last,
}

/// Ensure [`PhysicsWorld::integration_parameters`] [`IntegrationParameters::dt`] is set correct.
/// [`RigidBody::user_data`] and [`Collider::user_data`] is used by this plugin to track their
/// entity.
/// [`RigidBody`] schould be inserted with [`RapierRigidBody`].
/// [`Collider`] schould be inserted with [`RapierCollider`].
/// Only the [`Transform`] is taken into account which means only the root entity schould be a
/// physics entity.
pub struct RapierPlugin {
    schedule: Interned<dyn ScheduleLabel>,
    physics_world_builder: Box<dyn Fn() -> PhysicsWorld + Send + Sync + 'static>,
    physics_hooks:
        Box<dyn Fn() -> Box<dyn PhysicsHooks + Send + Sync + 'static> + Send + Sync + 'static>,
}

impl Default for RapierPlugin {
    fn default() -> Self {
        Self {
            schedule: FixedPostUpdate.intern(),
            physics_world_builder: Box::new(PhysicsWorld::default),
            physics_hooks: Box::new(|| Box::new(())),
        }
    }
}

impl Plugin for RapierPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(RapierPhysicsWorld {
            world: (self.physics_world_builder)(),
            physics_hooks: (self.physics_hooks)(),
        })
        .configure_sets(
            self.schedule,
            (
                RapierUserSystems::First,
                RapierUserSystems::PreStep,
                RapierSystems::Step,
                RapierUserSystems::PostStep,
                RapierSystems::Sync,
                RapierUserSystems::Last,
            )
                .chain(),
        )
        .add_systems(
            self.schedule,
            (
                step.in_set(RapierSystems::Step),
                sync.in_set(RapierSystems::Sync),
            )
                .chain(),
        );

        #[cfg(debug_assertions)]
        app.add_systems(
            self.schedule,
            debug_assert_user_data.after(RapierSystems::Sync),
        );
    }
}

impl RapierPlugin {
    pub fn in_schedule(mut self, schedule: impl ScheduleLabel) -> Self {
        self.schedule = schedule.intern();
        self
    }

    pub fn physics_world_builder<F>(mut self, physics_world_builder: F) -> Self
    where
        F: Fn() -> PhysicsWorld + Send + Sync + 'static,
    {
        self.physics_world_builder = Box::new(physics_world_builder);
        self
    }

    pub fn physics_hooks<T>(mut self, physics_hooks: T) -> Self
    where
        T: Fn() -> Box<dyn PhysicsHooks + Send + Sync + 'static> + Send + Sync + 'static,
    {
        self.physics_hooks = Box::new(physics_hooks);
        self
    }
}

fn step(
    mut physics_world: ResMut<RapierPhysicsWorld>,
    physics_world_context: RapierPhysicsWorldContext,
    events: Local<RapierEvents>,
    mut commands: Commands,
) {
    let RapierEvents {
        channel_event_collector,
        collision_event_rx,
        contact_force_event_rx,
        soft_body_tear_event_rx,
    } = &*events;

    physics_world.step(channel_event_collector);

    #[derive(Clone, Copy)]
    struct CollisionEntity {
        entity: Entity,
        can_recive: bool,
    }
    let collision_entity = |ch, active_events| {
        let c = physics_world.colliders.get(ch)?;
        let can_recive = c.active_events().contains(active_events);
        let entity = physics_world.entity_of_collider_and_handle(&physics_world_context, c, ch)?;
        Some(CollisionEntity { entity, can_recive })
    };
    while let Ok(event) = collision_event_rx.try_recv() {
        let ch1 = event.collider1();
        let ch2 = event.collider2();

        let ce1 = collision_entity(ch1, ActiveEvents::COLLISION_EVENTS);
        let ce2 = collision_entity(ch2, ActiveEvents::COLLISION_EVENTS);

        if let Some(CollisionEntity {
            entity: entity1,
            can_recive: true,
        }) = ce1
        {
            commands.trigger(RapierCollisionEvent {
                entity1,
                entity2: ce2.map(|ce| ce.entity),
                event,
            });
        }
        if let Some(CollisionEntity {
            entity: entity1,
            can_recive: true,
        }) = ce2
        {
            let mut swapped_event = event;
            match &mut swapped_event {
                CollisionEvent::Started(ch1, ch2, _flags)
                | CollisionEvent::Stopped(ch1, ch2, _flags) => mem::swap(ch1, ch2),
            }
            commands.trigger(RapierCollisionEvent {
                entity1,
                entity2: ce1.map(|ce| ce.entity),
                event: swapped_event,
            });
        }
    }
    while let Ok(event) = contact_force_event_rx.try_recv() {
        let ch1 = event.collider1;
        let ch2 = event.collider2;

        let ce1 = collision_entity(ch1, ActiveEvents::CONTACT_FORCE_EVENTS);
        let ce2 = collision_entity(ch2, ActiveEvents::CONTACT_FORCE_EVENTS);

        if let Some(CollisionEntity {
            entity: entity1,
            can_recive: true,
        }) = ce1
        {
            commands.trigger(RapierContactForceEvent {
                entity1,
                entity2: ce2.map(|ce| ce.entity),
                event,
            });
        }
        if let Some(CollisionEntity {
            entity: entity1,
            can_recive: true,
        }) = ce2
        {
            let swapped_event = ContactForceEvent {
                collider1: event.collider2,
                collider2: event.collider1,
                total_force: event.total_force,
                total_force_magnitude: event.total_force_magnitude,
                max_force_direction: event.max_force_direction,
                max_force_magnitude: event.max_force_magnitude,
                started: event.started,
            };
            commands.trigger(RapierContactForceEvent {
                entity1,
                entity2: ce1.map(|ce| ce.entity),
                event: swapped_event,
            });
        }
    }
    while let Ok(event) = soft_body_tear_event_rx.try_recv() {
        commands.trigger(RapierSoftBodyTearEvent(event));
    }
}

#[allow(clippy::type_complexity)]
fn sync(
    physics_world: Res<RapierPhysicsWorld>,
    mut transform_params: ParamSet<(
        Query<(&mut Transform, &RapierRigidBody)>,
        Query<
            (&mut Transform, &RapierRigidBody),
            Or<(Changed<RapierRigidBody>, Changed<Transform>)>,
        >,
        Query<(&mut Transform, &RapierCollider), Or<(Changed<RapierCollider>, Changed<Transform>)>>,
    )>,
) {
    let mut rigid_body_transforms = transform_params.p0();
    for (rbh, rb) in physics_world.active_bodies() {
        let Some(entity) = user_data_to_entity(rb.user_data) else {
            continue;
        };
        let Ok((mut transform, rrb)) = rigid_body_transforms.get_mut(entity) else {
            continue;
        };
        if rbh != rrb.handle {
            continue;
        }
        *transform = pose_to_transform(rb.position(), rrb.z_index);
    }
    for (mut transform, rrb) in transform_params.p1() {
        if let Some(rb) = physics_world.bodies.get(rrb.handle) {
            *transform = pose_to_transform(rb.position(), rrb.z_index);
        };
    }
    for (mut transform, rc) in transform_params.p2() {
        if let Some(c) = physics_world.colliders.get(rc.handle) {
            *transform = pose_to_transform(c.position(), rc.z_index);
        };
    }
}

#[cfg(debug_assertions)]
fn debug_assert_user_data(
    physics_world: Res<RapierPhysicsWorld>,
    rigid_bodies: Query<(Entity, &RapierRigidBody)>,
    colliders: Query<(Entity, &RapierCollider)>,
) {
    for (entity, rb) in rigid_bodies {
        if let Some(rb) = physics_world.bodies.get(rb.handle) {
            if let Some(entity_from_user_data) = user_data_to_entity(rb.user_data)
                && entity_from_user_data != entity
            {
                error!(
                    "Entity ({entity}) has the RapierRigidBody component with a valid \
                    RigidBodyHandle that points to a RigidBody with invalid user_data."
                );
            }
        } else {
            error!(
                "Entity ({entity}) has the RapierRigidBody component with an invalid \
                RigidBodyHandle."
            );
        }
    }
    for (entity, c) in colliders {
        if let Some(c) = physics_world.colliders.get(c.handle) {
            if let Some(entity_from_user_data) = user_data_to_entity(c.user_data)
                && entity_from_user_data != entity
            {
                error!(
                    "Entity ({entity}) has the RapierColliderHandle component with a valid \
                    ColliderHandle that points to a Collider with invalid user_data."
                );
            }
        } else {
            error!(
                "Entity ({entity}) has the RapierColliderHandle component with an invalid \
                ColliderHandle."
            );
        }
    }
}
