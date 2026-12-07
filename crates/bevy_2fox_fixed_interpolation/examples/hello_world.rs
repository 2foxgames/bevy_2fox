use bevy::prelude::*;
use bevy_2fox_fixed_interpolation::prelude::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, TransformFixedInterpolationPlugin::default()))
        .insert_resource(Time::<Fixed>::from_duration(
            std::time::Duration::from_secs(1),
        ))
        .add_systems(Startup, startup)
        .add_systems(FixedUpdate, (fixed, reset_fixed).chain())
        .add_systems(Update, (update, reset_update).chain())
        .run();
}

fn startup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::sized(Vec2::splat(50.0)),
        TransformFixedInterpolation::default(),
    ));
}

fn fixed(mut transform: Single<&mut Transform, With<Sprite>>, btn: Res<ButtonInput<MouseButton>>) {
    if btn.pressed(MouseButton::Left) {
        transform.translation.x = -100.0;
        transform.translation.y = -100.0;
        transform.rotation = Quat::from_rotation_z(135.0_f32.to_radians());
        transform.scale = Vec2::splat(4.0).extend(1.0);
    }
}

fn reset_fixed(
    sprite: Single<Entity, With<Sprite>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut transform_fixed_interpolation_helper: TransformFixedInterpolationHelper,
) {
    if keys.pressed(KeyCode::KeyF) {
        transform_fixed_interpolation_helper.reset(*sprite);
        //transform_fixed_interpolation_helper.reset_to(*sprite, Transform::IDENTITY);
    }
}

fn update(mut transform: Single<&mut Transform, With<Sprite>>, btn: Res<ButtonInput<MouseButton>>) {
    if btn.just_released(MouseButton::Right) {
        transform.translation.x = 100.0;
        transform.translation.y = 100.0;
        transform.rotation = Quat::IDENTITY;
        transform.scale = Vec3::splat(1.0);
    }
}

fn reset_update(
    sprite: Single<Entity, With<Sprite>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut transform_fixed_interpolation_helper: TransformFixedInterpolationHelper,
) {
    if keys.pressed(KeyCode::KeyU) {
        transform_fixed_interpolation_helper.reset(*sprite);
        //transform_fixed_interpolation_helper.reset_to(*sprite, Transform::IDENTITY);
    }
}
