pub use rapier2d;

use bevy::{
    ecs::{
        intern::Interned, lifecycle::HookContext, schedule::ScheduleLabel, world::DeferredWorld,
    },
    prelude::*,
};
use prelude::*;
use std::sync::mpsc;

#[cfg(feature = "debug_render")]
pub mod render;

pub mod prelude {
    #[cfg(feature = "debug_render")]
    pub use super::render::*;
    pub use super::{
        InsertRapierCollider, InsertRapierRigidBody, RapierColliderHandle, RapierCollisionEvent,
        RapierPhysicsWorld, RapierPlugin, RapierRigidBodyHandles, RapierSystems, transform_to_pose,
        update_transform_with_pose,
    };
    pub use bevy::prelude::Rot2 as BevyRot2;
    pub use rapier2d::prelude::{self::*, Rot2 as RapierRot2};
}

/// This set exists in [`RapierPlugin::schedule`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RapierSystems {
    SyncRapier,
    Step,
    SyncBevy,
}

/// Ensure [`PhysicsWorld::integration_parameters`] [`IntegrationParameters::dt`] is set correct.
/// [`RigidBody::user_data`] and [`Collider::user_data`] is used by this plugin to track their
/// entity.
/// [`RigidBody`] schould be inserted with [`InsertRapierRigidBody`] or [`RapierRigidBodyHandles`].
/// [`Collider`] schould be inserted with [`InsertRapierCollider`] or [`RapierColliderHandle`].
/// Only the [`Transform`] is taken into account which means only the root entity schould be a
/// physics entity.
pub struct RapierPlugin {
    schedule: Interned<dyn ScheduleLabel>,
    physics_world_builder: Box<dyn Fn() -> PhysicsWorld + Send + Sync + 'static>,
}

impl Default for RapierPlugin {
    fn default() -> Self {
        Self {
            schedule: FixedPostUpdate.intern(),
            physics_world_builder: Box::new(PhysicsWorld::default),
        }
    }
}

impl Plugin for RapierPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(RapierPhysicsWorld((self.physics_world_builder)()))
            .configure_sets(
                self.schedule,
                (
                    RapierSystems::SyncRapier,
                    RapierSystems::Step,
                    RapierSystems::SyncBevy,
                )
                    .chain(),
            )
            .add_systems(
                self.schedule,
                (
                    sync_rapier.in_set(RapierSystems::SyncRapier),
                    step.in_set(RapierSystems::Step),
                    sync_bevy.in_set(RapierSystems::SyncBevy),
                )
                    .chain(),
            );

        #[cfg(debug_assertions)]
        app.add_systems(
            self.schedule,
            debug_assert_user_data.after(RapierSystems::SyncBevy),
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
}

fn sync_rapier(
    mut physics_world: ResMut<RapierPhysicsWorld>,
    insert_rigid_bodies: Query<(Entity, &InsertRapierRigidBody)>,
    insert_colliders: Query<(Entity, &InsertRapierCollider)>,
    mut commands: Commands,
) {
    for (entity, insert_rigid_body) in insert_rigid_bodies {
        let (rbh, ch) = physics_world.insert(
            insert_rigid_body.rigid_body.build(),
            insert_rigid_body.collider.build(),
        );
        commands
            .entity(entity)
            .insert(RapierRigidBodyHandles {
                rigid_body: rbh,
                collider: ch,
            })
            .remove::<InsertRapierRigidBody>();
    }
    for (entity, insert_collider) in insert_colliders {
        let ch = physics_world.insert_collider(insert_collider.collider.build(), None);
        commands
            .entity(entity)
            .insert(RapierColliderHandle(ch))
            .remove::<InsertRapierCollider>();
    }
}

fn step(
    mut physics_world: ResMut<RapierPhysicsWorld>,
    rigid_bodies: Query<&RapierRigidBodyHandles>,
    colliders: Query<&RapierColliderHandle>,
    mut channel: Local<Option<(CollisionEventSender, mpsc::Receiver<CollisionEvent>)>>,
    mut commands: Commands,
) {
    let (collision_event_tx, collision_event_rx) = channel.get_or_insert_with(|| {
        let (collision_event_tx, collision_event_rx) = mpsc::channel();
        (CollisionEventSender(collision_event_tx), collision_event_rx)
    });

    physics_world.step_with_events(&(), collision_event_tx);

    #[derive(Clone, Copy)]
    struct CollisionEntity {
        entity: Entity,
        can_recive: bool,
    }
    let collision_entity = |ch| {
        physics_world.colliders.get(ch).and_then(|c| {
            let ce = CollisionEntity {
                entity: user_data_to_entity(c.user_data)?,
                can_recive: c.active_events().contains(ActiveEvents::COLLISION_EVENTS),
            };

            if !ce.can_recive {
                return Some(ce);
            }

            let collider_roundtrip_success = colliders.get(ce.entity).is_ok_and(|rch| **rch == ch);
            if collider_roundtrip_success {
                return Some(ce);
            }

            let rigid_body_roundtrip_success = rigid_bodies
                .get(ce.entity)
                .ok()
                .zip(c.parent())
                .is_some_and(|(rrbh, rbh)| rrbh.rigid_body == rbh && rrbh.collider == ch);
            rigid_body_roundtrip_success.then_some(ce)
        })
    };
    while let Ok(event) = collision_event_rx.try_recv() {
        let ch1 = event.collider1();
        let ch2 = event.collider2();

        let ce1 = collision_entity(ch1);
        let ce2 = collision_entity(ch2);

        let collision_pairs = [(ce1, ce2), (ce2, ce1)];
        for (ce, ce_other) in collision_pairs {
            if let Some(CollisionEntity {
                entity,
                can_recive: true,
            }) = ce
            {
                commands.trigger(RapierCollisionEvent {
                    entity,
                    other: ce_other.map(|ce| ce.entity),
                    event,
                });
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn sync_bevy(
    physics_world: Res<RapierPhysicsWorld>,
    mut transform_params: ParamSet<(
        Query<(&mut Transform, &RapierRigidBodyHandles)>,
        Query<(&mut Transform, &RapierRigidBodyHandles), Changed<Transform>>,
        Query<(&mut Transform, &RapierColliderHandle), Changed<Transform>>,
    )>,
) {
    let mut rigid_body_transforms = transform_params.p0();
    for (rbh, rb) in physics_world.active_bodies() {
        let Some(entity) = user_data_to_entity(rb.user_data) else {
            continue;
        };
        let Ok((mut transform, rrbh)) = rigid_body_transforms.get_mut(entity) else {
            continue;
        };
        if rbh != rrbh.rigid_body {
            continue;
        }
        update_transform_with_pose(&mut transform, rb.position());
    }

    for (mut transform, rbh) in transform_params.p1() {
        let Some(rb) = physics_world.bodies.get(rbh.rigid_body) else {
            continue;
        };
        update_transform_with_pose(&mut transform, rb.position());
    }

    for (mut transform, ch) in transform_params.p2() {
        let Some(c) = physics_world.colliders.get(**ch) else {
            continue;
        };
        update_transform_with_pose(&mut transform, c.position());
    }
}

#[cfg(debug_assertions)]
fn debug_assert_user_data(
    physics_world: Res<RapierPhysicsWorld>,
    rigid_bodies: Query<(Entity, &RapierRigidBodyHandles)>,
    colliders: Query<(Entity, &RapierColliderHandle)>,
) {
    for (entity, rbh) in rigid_bodies {
        if let Some(rb) = physics_world.bodies.get(rbh.rigid_body) {
            if let Some(entity_from_user_data) = user_data_to_entity(rb.user_data)
                && entity_from_user_data != entity
            {
                error!(
                    "Entity ({entity}) has the RapierRigidBodyHandles component with a valid \
                    RigidBodyHandle that points to a RigidBody with invalid user_data."
                );
            }
        } else {
            error!(
                "Entity ({entity}) has the RapierRigidBodyHandles component with an invalid \
                RigidBodyHandle."
            );
        }
    }

    for (entity, ch) in colliders {
        if let Some(c) = physics_world.colliders.get(**ch) {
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

#[derive(Resource, Deref, DerefMut)]
pub struct RapierPhysicsWorld(PhysicsWorld);

/// On [`Component`] insert the [`Transform`] is set to the [`RigidBodyBuilder::position`].
/// On [`PhysicsWorld`] insert [`RapierRigidBodyHandles`] is inserted to the entity and this
/// component is removed.
/// [`RigidBody::user_data`] and [`Collider::user_data`] is used by this plugin to track their
/// entity.
#[derive(Component, Debug)]
#[require(Transform)]
#[component(on_insert = insert_rigid_body_on_insert)]
pub struct InsertRapierRigidBody {
    pub rigid_body: RigidBodyBuilder,
    pub collider: ColliderBuilder,
    /// The [`Transform::translation`] z is set to this value when this component is inserted.
    /// The other parts of the [`Transform`] come from the [`RigidBodyBuilder::position`].
    pub z_index: f32,
}

fn insert_rigid_body_on_insert(mut world: DeferredWorld, cx: HookContext) {
    let mut entity = world.entity_mut(cx.entity);
    let Some((rb_position, z_index)) = entity
        .get::<InsertRapierRigidBody>()
        .map(|irb| (irb.rigid_body.position, irb.z_index))
    else {
        return;
    };
    if let Some(mut transform) = entity.get_mut::<Transform>() {
        update_transform_with_pose(&mut transform, &rb_position);
        transform.translation.z = z_index;
    }
}

/// On [`Component`] insert the [`RigidBody::user_data`] and [`Collider::user_data`] is set to track
/// their entity.
/// The [`Transform`] component of an entity with this component is always set to the [`RigidBody`]
/// [`Pose`] in the [`RapierSystems::SyncBevy`] system set.
#[derive(Component, Debug, PartialEq, Eq, Hash)]
#[require(Transform)]
#[component(on_insert = rigid_body_handle_on_insert, on_discard = rigid_body_handle_on_discard)]
pub struct RapierRigidBodyHandles {
    pub rigid_body: RigidBodyHandle,
    pub collider: ColliderHandle,
}

fn rigid_body_handle_on_insert(mut world: DeferredWorld, cx: HookContext) {
    let Some((rbh, ch)) = world
        .get::<RapierRigidBodyHandles>(cx.entity)
        .map(|rbh| (rbh.rigid_body, rbh.collider))
    else {
        return;
    };
    let mut physics_world = world.resource_mut::<RapierPhysicsWorld>();
    let user_data = entity_to_user_data(cx.entity);
    if let Some(rb) = physics_world.bodies.get_mut(rbh) {
        rb.user_data = user_data;
    };
    if let Some(c) = physics_world.colliders.get_mut(ch) {
        c.user_data = user_data;
    };
}

fn rigid_body_handle_on_discard(mut world: DeferredWorld, cx: HookContext) {
    let Some(rbh) = world
        .get::<RapierRigidBodyHandles>(cx.entity)
        .map(|rbh| rbh.rigid_body)
    else {
        return;
    };
    let mut physics_world = world.resource_mut::<RapierPhysicsWorld>();
    if physics_world.remove_body(rbh).is_none() {
        error!("Entity contained invalid RapierRigidBodyHandles.");
    }
}

/// On [`Component`] insert the [`Transform`] is set to the [`ColliderBuilder::position`].
/// On [`PhysicsWorld`] insert [`RapierColliderHandle`] is inserted to the entity and this component
/// is removed.
/// [`Collider::user_data`] is used by this plugin to track the entity.
#[derive(Component, Debug)]
#[require(Transform)]
#[component(on_insert = insert_collider_on_insert)]
pub struct InsertRapierCollider {
    pub collider: ColliderBuilder,
    /// The [`Transform::translation`] z is set to this value when this component is inserted.
    /// The other parts of the [`Transform`] come from the [`ColliderBuilder::position`].
    pub z_index: f32,
}

fn insert_collider_on_insert(mut world: DeferredWorld, cx: HookContext) {
    let mut entity = world.entity_mut(cx.entity);
    let Some((c_position, z_index)) = entity
        .get::<InsertRapierCollider>()
        .map(|ic| (ic.collider.position, ic.z_index))
    else {
        return;
    };
    if let Some(mut transform) = entity.get_mut::<Transform>() {
        update_transform_with_pose(&mut transform, &c_position);
        transform.translation.z = z_index;
    }
}

/// On [`Component`] insert the [`Collider::user_data`] is set to track their entity.
/// The [`Transform`] component of an entity with this component is always set to the [`Collider`]
/// [`Pose`] in the [`RapierSystems::SyncBevy`] system set. The translation z remains unchanged.
#[derive(Component, Deref, DerefMut, Debug, PartialEq, Eq, Hash)]
#[require(Transform)]
#[component(on_insert = collider_handle_on_insert, on_discard = collider_handle_on_discard)]
pub struct RapierColliderHandle(pub ColliderHandle);

fn collider_handle_on_insert(mut world: DeferredWorld, cx: HookContext) {
    let Some(ch) = world.get::<RapierColliderHandle>(cx.entity).map(|ch| **ch) else {
        return;
    };
    let mut physics_world = world.resource_mut::<RapierPhysicsWorld>();
    if let Some(c) = physics_world.colliders.get_mut(ch) {
        c.user_data = entity_to_user_data(cx.entity);
    }
}

fn collider_handle_on_discard(mut world: DeferredWorld, cx: HookContext) {
    let Some(ch) = world.get::<RapierColliderHandle>(cx.entity).map(|ch| **ch) else {
        return;
    };
    let mut physics_world = world.resource_mut::<RapierPhysicsWorld>();
    if physics_world.remove_collider(ch).is_none() {
        error!("Entity contained an invalid RapierColliderHandle.");
    }
}

#[derive(EntityEvent, Debug, Copy, Clone)]
pub struct RapierCollisionEvent {
    #[event_target]
    pub entity: Entity,
    pub other: Option<Entity>,
    pub event: CollisionEvent,
}

#[derive(Deref, DerefMut)]
struct CollisionEventSender(mpsc::Sender<CollisionEvent>);

impl EventHandler for CollisionEventSender {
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

pub fn entity_to_user_data(entity: Entity) -> u128 {
    entity.to_bits() as u128
}

pub fn user_data_to_entity(user_data: u128) -> Option<Entity> {
    Entity::try_from_bits(user_data.try_into().ok()?)
}

pub fn transform_to_pose(transform: &Transform) -> Pose {
    Pose {
        rotation: RapierRot2::from_angle(transform.rotation.to_euler(EulerRot::XYZ).2),
        translation: transform.translation.truncate(),
    }
}

pub fn update_transform_with_pose(transform: &mut Transform, pose: &Pose) {
    let Pose {
        rotation,
        translation,
    } = pose;
    transform.translation = translation.extend(transform.translation.z);
    transform.rotation = Quat::from_rotation_z(rotation.angle());
    transform.scale = Vec3::ONE;
}
