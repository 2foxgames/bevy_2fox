Generic fixed main loop component interpolation.

Changing the component between `FixedFirst` and `FixedLast` will ease the component.
Changing them elsewhere will reset the easing.
You can reset or reset the easing with the provided helper.

See `src/transform.rs` for a detailed example implementation.

Linear `Transform` interpolation is already implemented and activated with the `transform` default
feature.

There simpler type aliases defined to remove the generics.

Use it like:
```rust
use bevy::prelude::*;
use bevy_2fox_fixed_interpolation::prelude::*;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            // See code for more settings.
            TransformFixedInterpolationPlugin::default()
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
        // See code for more settings.
        TransformFixedInterpolation::default(),
    ));
}
```

See the code and 'exampes/hello_world.rs' for more.
