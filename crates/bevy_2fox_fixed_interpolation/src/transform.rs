use super::prelude::*;
use bevy::prelude::*;
use bitflags::bitflags;

pub type TransformFixedInterpolationPlugin =
    FixedInterpolationPlugin<Transform, TransformFixedInterpolationData>;
pub type TransformFixedInterpolation =
    FixedInterpolation<Transform, TransformFixedInterpolationData>;
pub type TransformFixedInterpolationHelper<'w, 's> =
    FixedInterpolationHelper<'w, 's, Transform, TransformFixedInterpolationData>;

impl Default for TransformFixedInterpolationPlugin {
    fn default() -> Self {
        Self::ease_with(
            |fixed_time: Res<Time<Fixed>>,
             mut query: Query<(&mut Transform, &TransformFixedInterpolation)>| {
                let overstep_fraction = fixed_time.overstep_fraction();
                for (mut transform, interpolation) in &mut query {
                    let Some((start, end)) = interpolation.start_end() else {
                        continue;
                    };

                    let Transform {
                        translation,
                        rotation,
                        scale,
                    } = &mut *transform;

                    if !interpolation.translation_disabled() {
                        *translation = start.translation.lerp(end.translation, overstep_fraction);
                    }
                    if !interpolation.rotation_disabled() {
                        *rotation = start.rotation.slerp(end.rotation, overstep_fraction);
                    }
                    if !interpolation.scale_disabled() {
                        *scale = start.scale.lerp(end.scale, overstep_fraction);
                    }
                }
            },
        )
    }
}

impl TransformFixedInterpolation {
    pub fn all_disabled() -> Self {
        Self {
            data: TransformFixedInterpolationData::all(),
            ..default()
        }
    }

    pub fn translation() -> Self {
        Self::all_disabled().with_translation_disabled(false)
    }

    pub fn rotation() -> Self {
        Self::all_disabled().with_rotation_disabled(false)
    }

    pub fn scale() -> Self {
        Self::all_disabled().with_scale_disabled(false)
    }

    pub fn translation_rotation() -> Self {
        Self::translation().with_rotation_disabled(false)
    }

    pub fn translation_scale() -> Self {
        Self::translation().with_scale_disabled(false)
    }

    pub fn rotation_scale() -> Self {
        Self::rotation().with_scale_disabled(false)
    }

    pub fn with_translation_disabled(mut self, disabled: bool) -> Self {
        self.set_translation_disabled(disabled);
        self
    }

    pub fn set_translation_disabled(&mut self, disabled: bool) {
        if disabled {
            self.data_mut()
                .insert(TransformFixedInterpolationData::TRANSLATION_DISABLED);
        } else {
            self.data_mut()
                .remove(TransformFixedInterpolationData::TRANSLATION_DISABLED);
        }
    }

    pub fn translation_disabled(&self) -> bool {
        self.data()
            .contains(TransformFixedInterpolationData::TRANSLATION_DISABLED)
    }

    pub fn with_rotation_disabled(mut self, disabled: bool) -> Self {
        self.set_rotation_disabled(disabled);
        self
    }

    pub fn set_rotation_disabled(&mut self, disabled: bool) {
        if disabled {
            self.data_mut()
                .insert(TransformFixedInterpolationData::ROTATION_DISABLED);
        } else {
            self.data_mut()
                .remove(TransformFixedInterpolationData::ROTATION_DISABLED);
        }
    }

    pub fn rotation_disabled(&self) -> bool {
        self.data()
            .contains(TransformFixedInterpolationData::ROTATION_DISABLED)
    }

    pub fn with_scale_disabled(mut self, disabled: bool) -> Self {
        self.set_scale_disabled(disabled);
        self
    }

    pub fn set_scale_disabled(&mut self, disabled: bool) {
        if disabled {
            self.data_mut()
                .insert(TransformFixedInterpolationData::SCALE_DISABLED);
        } else {
            self.data_mut()
                .remove(TransformFixedInterpolationData::SCALE_DISABLED);
        }
    }

    pub fn scale_disabled(&self) -> bool {
        self.data()
            .contains(TransformFixedInterpolationData::SCALE_DISABLED)
    }
}

bitflags! {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub struct TransformFixedInterpolationData: u8 {
        const TRANSLATION_DISABLED = 1 << 0;
        const ROTATION_DISABLED    = 1 << 1;
        const SCALE_DISABLED       = 1 << 2;
    }
}
