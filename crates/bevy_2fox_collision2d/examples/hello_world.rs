use bevy::{
    asset::RenderAssetUsages, prelude::*, render::render_resource::PrimitiveTopology,
    sprite::Anchor,
};
use bevy_2fox_collision2d::prelude::*;
use bevy_2fox_fixed_interpolation::prelude::*;
use bevy_2fox_time_smoothing::prelude::*;

const X_EXTENT: f32 = 1000.0;
const Y_EXTENT: f32 = 150.0;
const THICKNESS: f32 = 5.0;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            TimeSmoothingPlugin::default(),
            TransformFixedInterpolationPlugin::default(),
            CollisionPlugin::default(),
            #[cfg(feature = "render_collider")]
            RenderColliderPlugin::default(),
        ))
        .add_observer(on_collision_start)
        .add_observer(on_collision_end)
        .add_systems(Startup, startup)
        .add_systems(PreUpdate, move_ground_to_input)
        .add_systems(FixedUpdate, rotate)
        .run();
}

fn startup(
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut commands: Commands,
) {
    commands.spawn(Camera2d);

    let voxel_size = Vec2::new(8.0, 16.0);
    let mut voxels = Vec::new();
    let mut voxel_vertices = Vec::new();
    for x in -4_i32..=4 {
        for y in -4_i32..=4 {
            if x.abs() == 4 || y.abs() == 4 || (x + y) % 2 == 0 {
                voxels.push(IVec2::new(x, y));

                let t = voxel_size * Vec2::new(x as f32, y as f32);
                let top_left = (t + (voxel_size * Vec2::new(0.0, 1.0))).extend(0.0);
                let top_right = (t + (voxel_size * Vec2::splat(1.0))).extend(0.0);
                let bottom_right = (t + (voxel_size * Vec2::new(1.0, 0.0))).extend(0.0);
                let bottom_left = t.extend(0.0);
                voxel_vertices.extend([
                    top_left,
                    top_right,
                    bottom_right,
                    bottom_right,
                    bottom_left,
                    top_left,
                ]);
            }
        }
    }
    let voxel_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    // No indices because this is just a test.
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, voxel_vertices);

    let shapes = [
        (SharedShape::ball(50.0), meshes.add(Circle::new(50.0))),
        (
            SharedShape::cuboid(25.0, 50.0),
            meshes.add(Rectangle::new(50.0, 100.0)),
        ),
        (
            SharedShape::capsule_y(25.0, 25.0),
            meshes.add(Capsule2d::new(25.0, 50.0)),
        ),
        (
            SharedShape::segment(Vec2::new(-50.0, 50.0), Vec2::new(50.0, -50.0)),
            meshes.add(Segment2d::new(
                Vec2::new(-50.0, 50.0),
                Vec2::new(50.0, -50.0),
            )),
        ),
        (
            SharedShape::triangle(
                Vec2::Y * 50.0,
                Vec2::new(-50.0, -50.0),
                Vec2::new(50.0, -50.0),
            ),
            meshes.add(Triangle2d::new(
                Vec2::Y * 50.0,
                Vec2::new(-50.0, -50.0),
                Vec2::new(50.0, -50.0),
            )),
        ),
        (
            SharedShape::voxels(voxel_size, &voxels),
            meshes.add(voxel_mesh),
        ),
        (
            SharedShape::polyline(
                vec![
                    Vec2::new(-50.0, 50.0),
                    Vec2::new(0.0, -50.0),
                    Vec2::new(50.0, 50.0),
                ],
                None,
            ),
            meshes.add(Polyline2d::new(vec![
                Vec2::new(-50.0, 50.0),
                Vec2::new(0.0, -50.0),
                Vec2::new(50.0, 50.0),
            ])),
        ),
        //meshes.add(CircularSector::new(50.0, 1.0)),
        //meshes.add(CircularSegment::new(50.0, 1.25)),
        //meshes.add(Ellipse::new(25.0, 50.0)),
        //meshes.add(Annulus::new(25.0, 50.0)),
        //meshes.add(Rhombus::new(75.0, 100.0)),
        //meshes.add(RegularPolygon::new(50.0, 6)),
    ];
    let num_shapes = shapes.len();

    for (i, (shape, mesh)) in shapes.into_iter().enumerate() {
        commands.spawn((
            Mesh2d(mesh),
            MeshMaterial2d(materials.add(Color::BLACK)),
            Collider::new(shape),
            CollisionLayers::filters_only(CollisionMask::LAYER_1),
            TransformFixedInterpolation::default(),
            Transform::from_xyz(
                // Distribute shapes from -X_EXTENT/2 to +X_EXTENT/2.
                -X_EXTENT / 2. + i as f32 / (num_shapes - 1) as f32 * X_EXTENT,
                Y_EXTENT / 2.,
                0.0,
            ),
        ));
    }

    let rings = [
        meshes.add(Circle::new(50.0).to_ring(THICKNESS)),
        // this visually produces an arc segment but this is not technically accurate
        meshes.add(Ring::new(
            CircularSector::new(50.0, 1.0),
            CircularSector::new(45.0, 1.0),
        )),
        meshes.add(CircularSegment::new(50.0, 1.25).to_ring(THICKNESS)),
        meshes.add({
            // This is an approximation; Ellipse does not implement Inset as concentric ellipses do not have parallel curves
            let outer = Ellipse::new(25.0, 50.0);
            let mut inner = outer;
            inner.half_size -= Vec2::splat(THICKNESS);
            Ring::new(outer, inner)
        }),
        // this is equivalent to the Annulus::new(25.0, 50.0) above
        meshes.add(Ring::new(Circle::new(50.0), Circle::new(25.0))),
        meshes.add(Capsule2d::new(25.0, 50.0).to_ring(THICKNESS)),
        meshes.add(Rhombus::new(75.0, 100.0).to_ring(THICKNESS)),
        meshes.add(Rectangle::new(50.0, 100.0).to_ring(THICKNESS)),
        meshes.add(RegularPolygon::new(50.0, 6).to_ring(THICKNESS)),
        meshes.add(
            Triangle2d::new(
                Vec2::Y * 50.0,
                Vec2::new(-50.0, -50.0),
                Vec2::new(50.0, -50.0),
            )
            .to_ring(THICKNESS),
        ),
    ];
    // Allow for 2 empty spaces
    let num_rings = rings.len() + 2;

    for (i, shape) in rings.into_iter().enumerate() {
        // Distribute colors evenly across the rainbow.
        let color = Color::hsl(360. * i as f32 / num_rings as f32, 0.95, 0.7);

        commands.spawn((
            Mesh2d(shape),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(
                // Distribute shapes from -X_EXTENT/2 to +X_EXTENT/2.
                -X_EXTENT / 2. + i as f32 / (num_rings - 1) as f32 * X_EXTENT,
                -Y_EXTENT / 2.,
                0.0,
            ),
        ));
    }

    commands.spawn((
        Ground,
        Sprite::from_color(Color::BLACK, Vec2::new(1000.0, 50.0)),
        Anchor::TOP_CENTER,
        Collider::new(SharedShape::halfspace(Vec2::new(0.0, 1.0))),
        CollisionLayers::memberships_only(CollisionMask::LAYER_1),
        TransformFixedInterpolation::default(),
        Transform::from_xyz(0.0, 500.0, -1.0),
    ));
}

fn on_collision_start(
    on: On<CollisionStart>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    material_hanles: Query<&MeshMaterial2d<ColorMaterial>>,
) {
    let Ok(material_handle) = material_hanles.get(on.event_target()) else {
        return;
    };
    let Some(mut material) = materials.get_mut(material_handle) else {
        return;
    };
    material.color = Color::WHITE;
}

fn on_collision_end(
    on: On<CollisionEnd>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    material_hanles: Query<&MeshMaterial2d<ColorMaterial>>,
) {
    let Ok(material_handle) = material_hanles.get(on.event_target()) else {
        return;
    };
    let Some(mut material) = materials.get_mut(material_handle) else {
        return;
    };
    material.color = Color::BLACK;
}

fn rotate(transforms: Query<&mut Transform, (With<Mesh2d>, Without<Ground>)>) {
    for mut transform in transforms {
        transform.rotate_z(-0.025);
    }
}

fn move_ground_to_input(
    touches: Res<Touches>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    ground: Single<(&mut Transform, &mut Sprite), With<Ground>>,
) {
    let (camera, camera_transform) = *camera;
    let (mut transform, mut sprite) = ground.into_inner();

    let pointer_position;
    if let Some(touch) = touches.iter().next()
        && let Ok(world_position) = camera.viewport_to_world_2d(camera_transform, touch.position())
    {
        pointer_position = touch.position();
        transform.translation.y = world_position.y;
    } else if let Some(cursor_position) = window.cursor_position()
        && let Ok(world_position) = camera.viewport_to_world_2d(camera_transform, cursor_position)
    {
        pointer_position = cursor_position;
        transform.translation.y = world_position.y;
    } else {
        return;
    }

    let size = window.size();
    sprite.custom_size = Some(Vec2::new(size.x, size.y - pointer_position.y));
}

#[derive(Component)]
struct Ground;
