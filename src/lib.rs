#[cfg(feature = "async_ecs_no_default")]
pub use bevy_2fox_async_ecs as async_ecs;

#[cfg(feature = "audio_no_default")]
pub use bevy_2fox_audio as audio;

#[cfg(feature = "collision2d_no_default")]
pub use bevy_2fox_collision2d as collision2d;

#[cfg(feature = "fixed_interpolation_no_default")]
pub use bevy_2fox_fixed_interpolation as fixed_interpolation;

#[cfg(feature = "pointer_order_no_default")]
pub use bevy_2fox_pointer_order as pointer_order;

#[cfg(feature = "sdl3_no_default")]
pub use bevy_2fox_sdl3 as sdl3;

#[cfg(feature = "time_smoothing_no_default")]
pub use bevy_2fox_time_smoothing as time_smoothing;

use bevy::app::plugin_group;

pub mod prelude {
    pub use super::TwoFoxDefaultPlugins;

    #[cfg(feature = "async_ecs_no_default")]
    pub use bevy_2fox_async_ecs::prelude::*;

    #[cfg(feature = "audio_no_default")]
    pub use bevy_2fox_audio::prelude::*;

    #[cfg(feature = "collision2d_no_default")]
    pub use bevy_2fox_collision2d::prelude::*;

    #[cfg(feature = "fixed_interpolation_no_default")]
    pub use bevy_2fox_fixed_interpolation::prelude::*;

    #[cfg(feature = "pointer_order_no_default")]
    pub use bevy_2fox_pointer_order::prelude::*;

    #[cfg(feature = "sdl3_no_default")]
    pub use bevy_2fox_sdl3::Sdl3Plugin;

    #[cfg(feature = "time_smoothing_no_default")]
    pub use bevy_2fox_time_smoothing::prelude::*;
}

plugin_group! {
    pub struct TwoFoxDefaultPlugins {
        #[cfg(feature = "time_smoothing_no_default")]
        bevy_2fox_time_smoothing:::TimeSmoothingPlugin,

        #[cfg(feature = "async_ecs_no_default")]
        bevy_2fox_async_ecs:::AsyncTaskPlugin,

        #[cfg(feature = "fixed_interpolation_no_default")]
        bevy_2fox_fixed_interpolation::transform:::TransformFixedInterpolationPlugin,

        #[cfg(feature = "pointer_order_no_default")]
        bevy_2fox_pointer_order:::PointerOrderPlugin,
    }
}
