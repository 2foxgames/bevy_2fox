use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*,
    render::render_resource::PrimitiveTopology, sprite::Anchor,
};
use bevy_2fox_collision2d::{
    parry2d::{
        self,
        shape::{Cuboid, HeightField, RoundConvexPolygon, RoundCuboid, TriMesh},
    },
    prelude::*,
};
use bevy_2fox_fixed_interpolation::prelude::*;
use bevy_2fox_time_smoothing::prelude::*;

const X_EXTENT: f32 = 1000.0;
const Y_EXTENT: f32 = 150.0;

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
    // No indices because this is just a demo.
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, voxel_vertices);

    let round_cuboid = RoundCuboid {
        inner_shape: Cuboid::new(Vec2::new(40.0, 80.0)),
        border_radius: 720.0_f32.to_radians(),
    };
    let mut round_cuboid_vertices = round_cuboid
        .to_polyline(20)
        .into_iter()
        .map(|v| v.extend(0.0))
        .collect::<Vec<_>>();
    round_cuboid_vertices.push(round_cuboid_vertices[0]);
    let round_cuboid_mesh = Mesh::new(
        PrimitiveTopology::LineStrip,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, round_cuboid_vertices);

    let round_triangle = RoundConvexPolygon {
        inner_shape: parry2d::shape::ConvexPolygon::from_convex_hull(&[
            Vec2::Y * 50.0,
            Vec2::new(-50.0, -50.0),
            Vec2::new(50.0, -50.0),
        ])
        .unwrap(),
        border_radius: 720.0_f32.to_radians(),
    };
    let mut round_triangle_vertices = round_triangle
        .to_polyline(20)
        .into_iter()
        .map(|v| v.extend(0.0))
        .collect::<Vec<_>>();
    round_triangle_vertices.push(round_triangle_vertices[0]);
    let round_triangle_mesh = Mesh::new(
        PrimitiveTopology::LineStrip,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, round_triangle_vertices);

    let round_convex_polygon = RoundConvexPolygon {
        inner_shape: parry2d::shape::ConvexPolygon::from_convex_hull(&[
            Vec2::new(-10.0, 30.0),
            Vec2::new(30.0, 10.0),
            Vec2::new(10.0, -20.0),
            Vec2::new(-30.0, -30.0),
        ])
        .unwrap(),
        border_radius: 720.0_f32.to_radians(),
    };
    let mut round_convex_polygon_vertices = round_convex_polygon
        .to_polyline(20)
        .into_iter()
        .map(|v| v.extend(0.0))
        .collect::<Vec<_>>();
    round_convex_polygon_vertices.push(round_convex_polygon_vertices[0]);
    let round_convex_polygon_mesh = Mesh::new(
        PrimitiveTopology::LineStrip,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, round_convex_polygon_vertices);

    let triangle_mesh = TriMesh::new(
        vec![
            Vec2::ZERO,
            Vec2::new(-20.0, -30.0),
            Vec2::new(-40.0, 20.0),
            Vec2::new(20.0, -30.0),
            Vec2::new(40.0, 20.0),
        ],
        vec![[0, 1, 2], [0, 3, 4]],
    )
    .unwrap();
    let triangle_mesh_vertices = triangle_mesh
        .vertices()
        .iter()
        .map(|v| v.extend(0.0))
        .collect::<Vec<_>>();
    let triangle_mesh_indices = triangle_mesh
        .indices()
        .iter()
        .flatten()
        .map(|i| *i as u16)
        .collect::<Vec<_>>();
    let triangle_mesh_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, triangle_mesh_vertices)
    .with_inserted_indices(Indices::U16(triangle_mesh_indices));

    let heightfield_scale = Vec2::new(800.0, 1.0);
    let heightfield = HeightField::new(
        vec![
            -50.0, -30.0, 40.0, -20.0, 0.0, -10.0, 30.0, 20.0, 10.0, -40.0, 50.0,
        ],
        heightfield_scale,
    );
    let heightfield_mesh = Polyline2d::new(heightfield.segments().map(|s| s.a).collect::<Vec<_>>());

    let mut heightfield_entity = commands.spawn((
        Mesh2d(meshes.add(heightfield_mesh)),
        MeshMaterial2d(materials.add(Color::BLACK)),
        Collider::new(SharedShape::new(heightfield)),
        CollisionLayers::filters_only(CollisionMask::LAYER_1),
        CollisionEvents::all(),
        TransformFixedInterpolation::default(),
        Transform::from_xyz(0.0, Y_EXTENT * 1.5, 0.0),
    ));
    heightfield_entity.insert(ChangeColorOf(heightfield_entity.id()));

    let upper_shapes = [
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
    ];
    let upper_shapes_len = upper_shapes.len();
    for (i, (shape, mesh)) in upper_shapes.into_iter().enumerate() {
        let entity = commands
            .spawn((
                RotateZ,
                Mesh2d(mesh),
                MeshMaterial2d(materials.add(Color::BLACK)),
                Collider::new(shape),
                CollisionLayers::filters_only(CollisionMask::LAYER_1),
                CollisionEvents::all(),
                TransformFixedInterpolation::default(),
                Transform::from_xyz(
                    // Distribute shapes from -X_EXTENT/2 to +X_EXTENT/2.
                    -X_EXTENT / 2. + i as f32 / (upper_shapes_len - 1) as f32 * X_EXTENT,
                    Y_EXTENT / 2.,
                    0.0,
                ),
            ))
            .id();
        commands.entity(entity).insert(ChangeColorOf(entity));
        if i == 0 {
            commands
                .entity(entity)
                .observe(|_: On<CollisionStart>| info!("Top left ball CollisionStart"))
                .observe(|_: On<CollisionEnd>| info!("Top left ball CollisionEnd"));
        }
    }

    let lower_shapes = [
        (
            SharedShape::compound(vec![(
                Pose2::new(Vec2::new(30.0, 60.0), 45.0_f32.to_radians()),
                SharedShape::cuboid(25.0, 50.0),
            )]),
            meshes.add(Rectangle::new(50.0, 100.0)),
            Transform::from_xyz(30.0, 60.0, 0.0)
                * Transform::from_rotation(Quat::from_rotation_z(45.0_f32.to_radians())),
        ),
        (
            SharedShape::convex_hull(&[
                Vec2::new(-10.0, 30.0),
                Vec2::new(30.0, 10.0),
                Vec2::new(10.0, -20.0),
                Vec2::new(-30.0, -30.0),
            ])
            .unwrap(),
            meshes.add(
                ConvexPolygon::new([
                    Vec2::new(-10.0, 30.0),
                    Vec2::new(30.0, 10.0),
                    Vec2::new(10.0, -20.0),
                    Vec2::new(-30.0, -30.0),
                ])
                .unwrap(),
            ),
            Transform::IDENTITY,
        ),
        (
            SharedShape::new(round_cuboid),
            meshes.add(round_cuboid_mesh),
            Transform::IDENTITY,
        ),
        (
            SharedShape::new(round_triangle),
            meshes.add(round_triangle_mesh),
            Transform::IDENTITY,
        ),
        (
            SharedShape::new(round_convex_polygon),
            meshes.add(round_convex_polygon_mesh),
            Transform::IDENTITY,
        ),
        (
            SharedShape::new(triangle_mesh),
            meshes.add(triangle_mesh_mesh),
            Transform::IDENTITY,
        ),
    ];
    let lower_shapes_len = lower_shapes.len();
    for (i, (shape, mesh, mesh_transform)) in lower_shapes.into_iter().enumerate() {
        let entity = commands
            .spawn((
                RotateZ,
                Collider::new(shape),
                CollisionLayers::filters_only(CollisionMask::LAYER_1),
                CollisionEvents::all(),
                TransformFixedInterpolation::default(),
                Transform::from_xyz(
                    // Distribute shapes from -X_EXTENT/2 to +X_EXTENT/2.
                    -X_EXTENT / 2. + i as f32 / (lower_shapes_len - 1) as f32 * X_EXTENT,
                    -Y_EXTENT / 2.,
                    0.0,
                ),
            ))
            .id();
        let child = commands
            .spawn((
                Mesh2d(mesh),
                MeshMaterial2d(materials.add(Color::BLACK)),
                mesh_transform,
            ))
            .id();
        commands
            .entity(entity)
            .add_child(child)
            .insert(ChangeColorOf(child));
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
    change_color_ofs: Query<&ChangeColorOf>,
) {
    let Ok(change_color_of) = change_color_ofs.get(on.event_target()) else {
        return;
    };
    let Ok(material_handle) = material_hanles.get(change_color_of.0) else {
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
    change_color_ofs: Query<&ChangeColorOf>,
) {
    let Ok(change_color_of) = change_color_ofs.get(on.event_target()) else {
        return;
    };
    let Ok(material_handle) = material_hanles.get(change_color_of.0) else {
        return;
    };
    let Some(mut material) = materials.get_mut(material_handle) else {
        return;
    };
    material.color = Color::BLACK;
}

fn rotate(transforms: Query<&mut Transform, With<RotateZ>>) {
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
    let translation_y;
    if let Some(touch) = touches.iter().next()
        && let Ok(world_position) = camera.viewport_to_world_2d(camera_transform, touch.position())
    {
        pointer_position = touch.position();
        translation_y = world_position.y;
    } else if let Some(cursor_position) = window.cursor_position()
        && let Ok(world_position) = camera.viewport_to_world_2d(camera_transform, cursor_position)
    {
        pointer_position = cursor_position;
        translation_y = world_position.y;
    } else {
        return;
    }

    let size = window.size();
    sprite.custom_size = Some(Vec2::new(size.x, size.y - pointer_position.y));
    if transform.translation.y != translation_y {
        transform.translation.y = translation_y;
    }
}

#[derive(Component)]
struct RotateZ;

#[derive(Component)]
struct ChangeColorOf(Entity);

#[derive(Component)]
struct Ground;
