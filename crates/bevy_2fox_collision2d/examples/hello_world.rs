use bevy::prelude::*;
use bevy_2fox_collision2d::prelude::*;
use bevy_2fox_fixed_interpolation::prelude::*;
use bevy_2fox_time_smoothing::prelude::*;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            TimeSmoothingPlugin::default(),
            TransformFixedInterpolationPlugin::default(),
            CollisionPlugin::default(),
            #[cfg(feature = "render_collider")]
            RenderColliderPlugin::default(),
        ))
        .add_systems(Startup, startup)
        .add_systems(FixedUpdate, update)
        .run();
}

#[derive(Component)]
struct Cuboid;

fn startup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands
        .spawn((
            Cuboid,
            Sprite::sized(Vec2::new(200.0, 50.0)),
            Collider::new(SharedShape::cuboid(100.0, 25.0)),
            CollisionLayers::none().filters(CollisionMask::LAYER_1),
            TransformFixedInterpolation::default(),
        ))
        .observe(
            |_: On<CollisionStart>, mut sprite: Single<&mut Sprite, With<Cuboid>>| {
                sprite.color = LinearRgba::RED.into();
            },
        )
        .observe(
            |_: On<CollisionEnd>, mut sprite: Single<&mut Sprite, With<Cuboid>>| {
                sprite.color = LinearRgba::GREEN.into();
            },
        );
    commands.spawn((
        Sprite::sized(Vec2::new(1000.0, 50.0)),
        Collider::new(SharedShape::cuboid(500.0, 25.0)),
        CollisionLayers::memberships_only(CollisionMask::LAYER_1),
        Transform::from_xyz(0.0, -100.0, -1.0),
    ));
}

fn update(mut transform: Single<&mut Transform, With<Cuboid>>) {
    transform.rotate_z(-0.05);
}
