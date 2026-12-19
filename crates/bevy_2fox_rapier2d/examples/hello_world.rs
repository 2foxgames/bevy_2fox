use bevy::prelude::*;
use bevy_2fox_fixed_interpolation::prelude::*;
use bevy_2fox_rapier2d::prelude::*;
use bevy_2fox_time_smoothing::prelude::*;
use std::time::Duration;

/// Corresponds to 64 Hz.
const FIXED_TIMESTEP: Duration = Duration::from_micros(15625);
const LENGTH_UNIT: f32 = 100.0;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            TimeSmoothingPlugin::default(),
            TransformFixedInterpolationPlugin::default(),
            RapierPlugin::default().physics_world_builder(|| {
                let mut physics_world = PhysicsWorld::default();
                physics_world.gravity *= 10.0;
                physics_world.integration_parameters.dt = FIXED_TIMESTEP.as_secs_f32();
                physics_world.integration_parameters.length_unit = LENGTH_UNIT;
                physics_world
            }),
            #[cfg(feature = "debug_render")]
            RapierDebugRenderPlugin::default(),
        ))
        .insert_resource(Time::<Fixed>::from_duration(FIXED_TIMESTEP))
        .add_systems(Startup, startup)
        .run();
}

fn startup(mut physics_world: ResMut<RapierPhysicsWorld>, mut commands: Commands) {
    commands.spawn(Camera2d);

    /* Create the ground. */
    let ground_collider_handle = physics_world.insert_collider(
        ColliderBuilder::cuboid(400.0, 10.0).translation(Vec2::new(0.0, -200.0)),
        None,
    );
    commands.spawn((
        RapierCollider {
            handle: ground_collider_handle,
            z_index: -1.0,
            remove_on_discard: true,
        },
        Sprite::sized(Vec2::new(800.0, 20.0)),
    ));

    /* Create the bouncing cuboid. */
    let (cuboid_rigid_body_handle, _) = physics_world.insert(
        RigidBodyBuilder::dynamic()
            .translation(Vector::new(0.0, 200.0))
            .rotation(45.0_f32.to_radians()),
        ColliderBuilder::cuboid(10.0, 20.0).restitution(0.7),
    );
    commands.spawn((
        RapierRigidBody {
            handle: cuboid_rigid_body_handle,
            z_index: 0.0,
            remove_on_discard: true,
        },
        TransformFixedInterpolation::default(),
        Sprite::sized(Vec2::new(20.0, 40.0)),
    ));
}
