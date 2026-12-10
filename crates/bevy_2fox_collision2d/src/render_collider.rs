use super::prelude::*;
use bevy::prelude::*;
use parry2d::shape::{Shape, TypedShape};
use std::num::NonZeroU32;

#[derive(SystemSet, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderColliderSystems;

pub struct RenderColliderPlugin {
    pub collider_color: Color,
    pub rotation_color: Color,
    pub aabb_color: Color,
    pub subdivisions: NonZeroU32,
    pub normal_scale: f32,
    pub collider_disabled: bool,
    pub rotation_disabled: bool,
    pub aabb_disabled: bool,
}

impl Default for RenderColliderPlugin {
    fn default() -> Self {
        Self {
            collider_color: LinearRgba::RED.into(),
            rotation_color: LinearRgba::GREEN.into(),
            aabb_color: LinearRgba::BLUE.into(),
            subdivisions: NonZeroU32::new(20).unwrap(),
            normal_scale: 50.0,
            collider_disabled: false,
            rotation_disabled: false,
            aabb_disabled: false,
        }
    }
}

impl Plugin for RenderColliderPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(RenderCollider {
            collider_color: self.collider_color,
            rotation_color: self.rotation_color,
            aabb_color: self.aabb_color,
            subdivisions: self.subdivisions,
            normal_scale: self.normal_scale,
            collider_disabled: self.collider_disabled,
            rotation_disabled: self.rotation_disabled,
            aabb_disabled: self.aabb_disabled,
        })
        .add_systems(PostUpdate, render.in_set(RenderColliderSystems));
    }
}

fn render(
    mut gizmos: Gizmos,
    render_collider: Res<RenderCollider>,
    collider_data: Query<&ColliderData, (With<Collider>, With<CollisionLayers>)>,
) {
    for data in collider_data {
        if let Some(cache) = data.cache() {
            render_collider.render(&mut gizmos, cache);
        };
    }
}

#[derive(Resource, Debug, Clone)]
pub struct RenderCollider {
    pub collider_color: Color,
    pub rotation_color: Color,
    pub aabb_color: Color,
    pub subdivisions: NonZeroU32,
    pub normal_scale: f32,
    pub collider_disabled: bool,
    pub rotation_disabled: bool,
    pub aabb_disabled: bool,
}

impl RenderCollider {
    fn render(&self, gizmos: &mut Gizmos, cache: &ColliderCache) {
        if !self.aabb_disabled {
            let center = cache.aabb.center();
            let size = cache.aabb.extents();
            gizmos.rect_2d(center, size, self.aabb_color);
        }

        if self.collider_disabled && self.rotation_disabled {
            return;
        }

        let shape = &cache.scaled_shape;
        let isometry2d = Isometry2d::new(
            cache.pose.translation,
            bevy::math::Rot2 {
                cos: cache.pose.rotation.cos(),
                sin: cache.pose.rotation.sin(),
            },
        );

        if !self.collider_disabled {
            render_shape(self, gizmos, shape.as_ref(), isometry2d);
        }

        if !self.rotation_disabled {
            let half_extents = if let TypedShape::HalfSpace(s) = shape.as_typed_shape() {
                (s.normal * self.normal_scale) * 0.5
            } else {
                cache.scaled_local_aabb.half_extents()
            };
            gizmos.arrow_2d(
                isometry2d.translation,
                isometry2d * Vec2::new(0.0, half_extents.y * 0.8),
                self.rotation_color,
            );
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
        //TypedShape::TriMesh(s) => {
        //    for tri in s.triangles() {
        //        self.render_shape(object, backend, &tri, pos, color)
        //    }
        //}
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
        //TypedShape::HeightField(s) => {
        //    for seg in s.segments() {
        //        self.render_shape(object, backend, &seg, pos, render_collider.collider_color)
        //    }
        //}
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
        _ => (),
        /*
                /*
                 * Round shapes.
                 */
                TypedShape::RoundTriangle(s) => {
                    // Parry doesn’t implement `to_polyline` for `RoundTriangle`, so convert it
                    // to a round convex polygon which discretizes to the same rounded boundary.
                    let tri = &s.inner_shape;
                    if let Some(inner_shape) = ConvexPolygon::from_convex_hull(&[tri.a, tri.b, tri.c]) {
                        let poly = RoundShape {
                            inner_shape,
                            border_radius: s.border_radius,
                        };
                        let vtx = poly.to_polyline(self.style.border_subdivisions);
                        backend.draw_line_strip(object, &vtx, pos, Vector::splat(1.0), color, true)
                    } else {
                        // Degenerate triangle: render the flat inner shape instead.
                        self.render_shape(object, backend, &s.inner_shape, pos, color)
                    }
                }
                // TypedShape::RoundTriMesh(s) => self.render_shape(backend, &s.inner_shape, pos, color),
                // TypedShape::RoundHeightField(s) => {
                //     self.render_shape(backend, &s.inner_shape, pos, color)
                // }
                TypedShape::RoundConvexPolygon(s) => {
                    let vtx = s.to_polyline(self.style.border_subdivisions);
                    backend.draw_line_strip(object, &vtx, pos, Vector::splat(1.0), color, true)
                }
                TypedShape::Custom(_) => {}
        */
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
