use super::prelude::*;
use bevy::prelude::*;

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
