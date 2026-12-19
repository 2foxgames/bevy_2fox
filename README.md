Current version: tag = "v0.7.0"

This repository includes all bevy related libraries that I need to develop a game with my brother.
At least all of them I could extract out of the game code.
Some of them are features that I would love to see in bevy itself.
Some of them are bug workarounds.
Some bug workarounds turned out as features.
All default feature plugins are in the `TwoFoxDefaultPlugins`.
Plugins for the workarounds have to be added separately.
For more information see the `README.md` in the libraries.

TwoFoxDefaultPlugins:
- bevy_2fox_async_ecs
- bevy_2fox_fixed_interpolation
- bevy_2fox_pointer_order
- bevy_2fox_relationship
- bevy_2fox_time_smoothing

Other:
- bevy_2fox_rapier2d

Workarounds:
- bevy_2fox_audio
- bevy_2fox_sdl3

```toml
bevy_2fox = {
    git = "https://github.com/2foxgames/bevy_2fox.git",
    #branch = "main",
    tag = "v0.7.0",
    features = [
        "audio",
        #"audio_no_default", # bevy_2fox_audio without default features.
    ],
}

# Just one
#bevy_2fox_audio = {
#    git = "https://github.com/2foxgames/bevy_2fox.git",
#    #branch = "main",
#    tag = "v0.7.0",
#    features = ["wav"],
#}

# Enable a feature only on a specific target os.
#[target.'cfg(target_os = "ios")'.dependencies]
#bevy_2fox = {
#    git = "https://github.com/2foxgames/bevy_2fox.git",
#    #branch = "main",
#    tag = "v0.7.0",
#    features = ["sdl3"],
#}
```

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
