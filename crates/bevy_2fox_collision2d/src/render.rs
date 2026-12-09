#[derive(SystemSet, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderCollisionSystems;

#[derive(Default)]
pub struct RenderColliderPlugin {
    pub disabled: bool,
}

impl Plugin for RenderColliderPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(RenderCollider {
            disabled: self.disabled,
        })
        .add_systems(PostUpdate, render.after(TransformSystems::Propagate));
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderCollider {
    pub disabled: bool,
}

fn render() {}
