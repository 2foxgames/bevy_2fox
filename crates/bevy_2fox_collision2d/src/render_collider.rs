use super::prelude::*;
use bevy::prelude::*;
use parry2d::shape::{RoundConvexPolygon, Shape, TypedShape};
use std::num::NonZeroU32;

#[derive(SystemSet, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderColliderSystems;

pub struct RenderColliderPlugin {
    pub collider_color: Color,
    pub rotation_color: Color,
    pub aabb_color: Color,
    pub unchanged_in_bvh_color: Color,
    pub subdivisions: NonZeroU32,
    pub normal_scale: f32,
    pub collider_disabled: bool,
    pub rotation_disabled: bool,
    pub aabb_disabled: bool,
    pub unchanged_in_bvh_disabled: bool,
}

impl Default for RenderColliderPlugin {
    fn default() -> Self {
        Self {
            collider_color: LinearRgba::RED.into(),
            rotation_color: LinearRgba::GREEN.into(),
            aabb_color: LinearRgba::BLUE.into(),
            unchanged_in_bvh_color: Color::WHITE,
            subdivisions: NonZeroU32::new(20).unwrap(),
            normal_scale: 50.0,
            collider_disabled: false,
            rotation_disabled: false,
            aabb_disabled: false,
            unchanged_in_bvh_disabled: false,
        }
    }
}

impl Plugin for RenderColliderPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(RenderCollider {
            collider_color: self.collider_color,
            rotation_color: self.rotation_color,
            aabb_color: self.aabb_color,
            unchanged_in_bvh_color: self.unchanged_in_bvh_color,
            subdivisions: self.subdivisions,
            normal_scale: self.normal_scale,
            collider_disabled: self.collider_disabled,
            rotation_disabled: self.rotation_disabled,
            aabb_disabled: self.aabb_disabled,
            unchanged_in_bvh_disabled: self.unchanged_in_bvh_disabled,
        })
        .add_systems(PostUpdate, render.in_set(RenderColliderSystems));
    }
}

fn render(
    mut gizmos: Gizmos,
    render_collider: Res<RenderCollider>,
    collider_data: Query<&ColliderData, (With<Collider>, With<CollisionLayers>)>,
) {
    if render_collider.all_disabled() {
        return;
    }

    for data in collider_data {
        render_collider.render(&mut gizmos, data);
    }
}

#[derive(Resource, Debug, Clone)]
pub struct RenderCollider {
    pub collider_color: Color,
    pub rotation_color: Color,
    pub aabb_color: Color,
    pub unchanged_in_bvh_color: Color,
    pub subdivisions: NonZeroU32,
    pub normal_scale: f32,
    pub collider_disabled: bool,
    pub rotation_disabled: bool,
    pub aabb_disabled: bool,
    pub unchanged_in_bvh_disabled: bool,
}

impl RenderCollider {
    pub fn all_disabled(&self) -> bool {
        self.collider_disabled
            && self.rotation_disabled
            && self.aabb_disabled
            && self.unchanged_in_bvh_disabled
    }

    fn render(&self, gizmos: &mut Gizmos, data: &ColliderData) {
        let Some(cache) = data.cache() else {
            return;
        };

        let shape = &cache.scaled_shape;
        let isometry2d = Isometry2d::new(
            cache.pose.translation,
            bevy::math::Rot2 {
                cos: cache.pose.rotation.cos(),
                sin: cache.pose.rotation.sin(),
            },
        );

        if !self.aabb_disabled {
            let center = cache.aabb.center();
            let size = cache.aabb.extents();
            gizmos.rect_2d(center, size, self.aabb_color);
        }

        if !self.collider_disabled {
            render_shape(self, gizmos, shape.as_ref(), isometry2d);
        }

        if !self.rotation_disabled {
            let half_extents = if let TypedShape::HalfSpace(s) = shape.as_typed_shape() {
                s.normal * self.normal_scale
            } else {
                cache.scaled_local_aabb.half_extents()
            };
            gizmos.arrow_2d(
                isometry2d.translation,
                isometry2d * Vec2::new(0.0, half_extents.y * 0.8),
                self.rotation_color,
            );
        }

        if !self.unchanged_in_bvh_disabled && data.unchanged_in_bvh() {
            let top_left;
            let top_right;
            let bottom_right;
            let bottom_left;
            if let TypedShape::HalfSpace(s) = shape.as_typed_shape() {
                let half_extents = Vec2::splat((s.normal * self.normal_scale).length());
                top_left = isometry2d * Vec2::new(-half_extents.x, half_extents.y);
                top_right = isometry2d * half_extents;
                bottom_right = isometry2d * Vec2::new(half_extents.x, -half_extents.y);
                bottom_left = isometry2d * -half_extents;
            } else {
                top_left = Vec2::new(cache.aabb.mins.x, cache.aabb.maxs.y);
                top_right = cache.aabb.maxs;
                bottom_right = Vec2::new(cache.aabb.maxs.x, cache.aabb.mins.y);
                bottom_left = cache.aabb.mins;
            };
            gizmos.line_2d(bottom_left, top_right, self.unchanged_in_bvh_color);
            gizmos.line_2d(bottom_right, top_left, self.unchanged_in_bvh_color);
        }
    }
}

fn render_shape(
    render_collider: &RenderCollider,
    gizmos: &mut Gizmos,
    shape: &dyn Shape,
    isometry2d: Isometry2d,
) {
    match shape.as_typed_shape() {
        TypedShape::Ball(s) => {
            gizmos.circle_2d(isometry2d, s.radius, render_collider.collider_color);
        }
        TypedShape::Cuboid(s) => {
            gizmos.rect_2d(
                isometry2d,
                s.half_extents * 2.0,
                render_collider.collider_color,
            );
        }
        TypedShape::Capsule(s) => {
            let vertices = s.to_polyline(render_collider.subdivisions.get());
            gizmos.lineloop_2d(
                vertices.into_iter().map(|v| isometry2d * v),
                render_collider.collider_color,
            );
        }
        TypedShape::Segment(s) => {
            gizmos.linestrip_2d(
                [s.a, s.b].map(|v| isometry2d * v),
                render_collider.collider_color,
            );
        }
        TypedShape::Triangle(s) => {
            gizmos.lineloop_2d(
                [s.a, s.b, s.c].map(|v| isometry2d * v),
                render_collider.collider_color,
            );
        }
        TypedShape::Voxels(s) => {
            let (vertices, indices) = s.to_polyline();
            draw_polyline(
                gizmos,
                &vertices,
                &indices,
                isometry2d,
                render_collider.collider_color,
            );
        }
        TypedShape::TriMesh(s) => {
            for triangle in s.triangles() {
                render_shape(render_collider, gizmos, &triangle, isometry2d);
            }
        }
        TypedShape::Polyline(s) => draw_polyline(
            gizmos,
            s.vertices(),
            s.indices(),
            isometry2d,
            render_collider.collider_color,
        ),
        TypedShape::HalfSpace(s) => {
            let normal_perp = s.normal.perp().try_normalize().unwrap_or_default();
            let a = isometry2d * (normal_perp * -10_000.0);
            let b = isometry2d * (normal_perp * 10_000.0);
            gizmos.line_2d(a, b, render_collider.collider_color);
            gizmos.arrow_2d(
                isometry2d.translation,
                isometry2d * (s.normal * render_collider.normal_scale),
                render_collider.collider_color,
            );
        }
        TypedShape::HeightField(s) => {
            for segment in s.segments() {
                render_shape(render_collider, gizmos, &segment, isometry2d);
            }
        }
        TypedShape::Compound(s) => {
            for (sub_pose, shape) in s.shapes() {
                let sub_isometry2d = Isometry2d::new(
                    sub_pose.translation,
                    bevy::math::Rot2 {
                        cos: sub_pose.rotation.cos(),
                        sin: sub_pose.rotation.sin(),
                    },
                );
                render_shape(
                    render_collider,
                    gizmos,
                    shape.as_ref(),
                    isometry2d * sub_isometry2d,
                );
            }
        }
        TypedShape::ConvexPolygon(s) => gizmos.lineloop_2d(
            s.points().iter().map(|p| isometry2d * *p),
            render_collider.collider_color,
        ),
        TypedShape::RoundCuboid(s) => {
            let vertices = s.to_polyline(render_collider.subdivisions.get());
            gizmos.lineloop_2d(
                vertices.into_iter().map(|v| isometry2d * v),
                render_collider.collider_color,
            )
        }
        TypedShape::RoundTriangle(s) => {
            // Parry doesn’t implement `to_polyline` for `RoundTriangle`, so convert it to a round
            // convex polygon which discretizes to the same rounded boundary.
            let triangle = &s.inner_shape;
            if let Some(inner_shape) = parry2d::shape::ConvexPolygon::from_convex_hull(&[
                triangle.a, triangle.b, triangle.c,
            ]) {
                let round_convex_polygon = RoundConvexPolygon {
                    inner_shape,
                    border_radius: s.border_radius,
                };
                render_shape(render_collider, gizmos, &round_convex_polygon, isometry2d);
            } else {
                // Degenerate triangle: render the flat inner shape instead.
                render_shape(render_collider, gizmos, &s.inner_shape, isometry2d);
            }
        }
        TypedShape::RoundConvexPolygon(s) => {
            let vertices = s.to_polyline(render_collider.subdivisions.get());
            gizmos.lineloop_2d(
                vertices.into_iter().map(|v| isometry2d * v),
                render_collider.collider_color,
            )
        }
        TypedShape::Custom(_) => {}
    }
}

fn draw_polyline(
    gizmos: &mut Gizmos,
    vertices: &[Vec2],
    indices: &[[u32; 2]],
    isometry2d: Isometry2d,
    color: impl Into<Color> + Copy,
) {
    for i in indices {
        let a = isometry2d * vertices[i[0] as usize];
        let b = isometry2d * vertices[i[1] as usize];
        gizmos.line_2d(a, b, color);
    }
}
