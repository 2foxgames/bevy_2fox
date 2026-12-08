use bevy::prelude::*;
use bevy_2fox::prelude::*;

#[bevy_main]
fn main() -> AppExit {
    App::new()
        .add_plugins((DefaultPlugins, TwoFoxDefaultPlugins))
        .run()
}
