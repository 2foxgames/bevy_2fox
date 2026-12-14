use super::prelude::*;
use bevy::prelude::*;

/// This set exists in [`PostUpdate`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RapierDebugRenderSystems;

pub struct RapierDebugRenderPlugin {
    debug_render_pipeline_builder: Box<dyn Fn() -> DebugRenderPipeline + Send + Sync + 'static>,
}

impl Default for RapierDebugRenderPlugin {
    fn default() -> Self {
        Self::new(|| {
            DebugRenderPipeline::new(
                DebugRenderStyle::default(),
                DebugRenderMode::COLLIDER_SHAPES
                    | DebugRenderMode::RIGID_BODY_AXES
                    | DebugRenderMode::SOLVER_CONTACTS
                    | DebugRenderMode::CONTACTS
                    | DebugRenderMode::COLLIDER_AABBS,
            )
        })
    }
}

impl Plugin for RapierDebugRenderPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(RapierDebugRenderPipeline((self
            .debug_render_pipeline_builder)(
        )))
        .add_systems(PostUpdate, render.in_set(RapierDebugRenderSystems));
    }
}

impl RapierDebugRenderPlugin {
    pub fn new<F>(debug_render_pipeline_builder: F) -> Self
    where
        F: Fn() -> DebugRenderPipeline + Send + Sync + 'static,
    {
        Self {
            debug_render_pipeline_builder: Box::new(debug_render_pipeline_builder),
        }
    }
}

fn render(
    gizmos: Gizmos,
    mut debug_render_pipeline: ResMut<RapierDebugRenderPipeline>,
    physics_world: Res<RapierPhysicsWorld>,
) {
    physics_world.debug_render(
        &mut debug_render_pipeline,
        &mut RapierDebugRenderBackend(gizmos),
    );
}

#[derive(Resource, Deref, DerefMut)]
pub struct RapierDebugRenderPipeline(DebugRenderPipeline);

#[derive(Deref, DerefMut)]
pub struct RapierDebugRenderBackend<'w, 's>(Gizmos<'w, 's>);

impl<'w, 's> DebugRenderBackend for RapierDebugRenderBackend<'w, 's> {
    fn draw_line(&mut self, _object: DebugRenderObject, a: Vec2, b: Vec2, color: DebugColor) {
        self.line_2d(a, b, Hsla::new(color[0], color[1], color[2], color[3]));
    }
}
