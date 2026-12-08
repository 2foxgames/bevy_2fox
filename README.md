This repository includes all bevy related libraries that I need to develop a game with my brother.
At least all of them I could extract out of the game code.
Some of them are features that I would love to see in bevy itself.
Some of them are bug workarounds.
Some bug workarounds turned out as features.
The features are enabled by default. The workarouds have to be enabled.
All default feature plugins are in the `TwoFoxDefaultPlugins`.
Plugins for the workarounds have to be added separately.
For more information see the `README.md` in the libraries.

Features:
- bevy_2fox_async_ecs
- bevy_2fox_fixed_interpolation
- bevy_2fox_pointer_order
- bevy_2fox_time_smoothing

Workarounds:
- bevy_2fox_audio
- bevy_2fox_sdl3

```rust
use bevy::prelude::*;
use bevy_2fox::prelude::*;

#[bevy_main]
fn main() -> AppExit {
    App::new()
        .add_plugins((DefaultPlugins, TwoFoxDefaultPlugins))
        .run()
}
```
