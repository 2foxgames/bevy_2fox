use super::prelude::*;
use bevy::prelude::*;
use parry2d::shape::{Shape, TypedShape};

#[derive(SystemSet, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderColliderSystems;

#[derive(Default)]
pub struct RenderColliderPlugin {
    pub aabb_disabled: bool,
    pub collider_disabled: bool,
}

impl Plugin for RenderColliderPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(RenderCollider {
            aabb_disabled: self.aabb_disabled,
            collider_disabled: self.collider_disabled,
        })
        .add_systems(PostUpdate, render.in_set(RenderColliderSystems));
    }
}

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderCollider {
    pub aabb_disabled: bool,
    pub collider_disabled: bool,
}

fn render(
    mut gizmos: Gizmos,
    render_collider: Res<RenderCollider>,
    collider_data: Query<&ColliderData, (With<Collider>, With<CollisionLayers>)>,
) {
    for data in collider_data {
        let Some(cache) = data.cache() else {
            continue;
        };

        if !render_collider.aabb_disabled {
            let center = cache.aabb.center();
            let size = cache.aabb.extents();
            gizmos.rect_2d(center, size, LinearRgba::GREEN)
        }

        if !render_collider.collider_disabled {
            let isometry2d = Isometry2d::new(
                cache.pose.translation,
                bevy::math::Rot2 {
                    cos: cache.pose.rotation.cos(),
                    sin: cache.pose.rotation.sin(),
                },
            );
            render_shape(
                &mut gizmos,
                cache.scaled_shape.as_ref(),
                isometry2d,
                LinearRgba::BLUE,
            );
        }
    }
}

fn render_shape(
    gizmos: &mut Gizmos,
    shape: &dyn Shape,
    isometry2d: Isometry2d,
    color: impl Into<Color>,
) {
    match shape.as_typed_shape() {
        /*
        TypedShape::Ball(s) => {
            let vtx = &self.instances[&TypeId::of::<Ball>()];
            backend.draw_line_strip(
                object,
                vtx,
                pos,
                Vector::splat(s.radius * 2.0),
                color,
                true,
            );
            // Draw a radius line to visualize rotation
            backend.draw_line(
                object,
                pos * Vector::new(s.radius * 0.2, 0.0),
                pos * Vector::new(s.radius * 0.8, 0.0),
                color,
            )
        }
        */
        TypedShape::Cuboid(s) => gizmos.rect_2d(isometry2d, s.half_extents * 2.0, color),
        _ => (),
        /*
                TypedShape::Capsule(s) => {
                    let vtx = s.to_polyline(self.style.subdivisions);
                    backend.draw_line_strip(object, &vtx, pos, Vector::splat(1.0), color, true)
                }
                TypedShape::Segment(s) => {
                    backend.draw_line_strip(object, &[s.a, s.b], pos, Vector::splat(1.0), color, false)
                }
                TypedShape::Triangle(s) => backend.draw_line_strip(
                    object,
                    &[s.a, s.b, s.c],
                    pos,
                    Vector::splat(1.0),
                    color,
                    true,
                ),
                TypedShape::TriMesh(s) => {
                    for tri in s.triangles() {
                        self.render_shape(object, backend, &tri, pos, color)
                    }
                }
                TypedShape::Polyline(s) => backend.draw_polyline(
                    object,
                    s.vertices(),
                    s.indices(),
                    pos,
                    Vector::splat(1.0),
                    color,
                ),
                TypedShape::HalfSpace(s) => {
                    let basis = s.normal.orthonormal_basis()[0];
                    let a = Vector::from(basis) * 10_000.0;
                    let b = Vector::from(basis) * -10_000.0;
                    backend.draw_line_strip(object, &[a, b], pos, Vector::splat(1.0), color, false)
                }
                TypedShape::HeightField(s) => {
                    for seg in s.segments() {
                        self.render_shape(object, backend, &seg, pos, color)
                    }
                }
                TypedShape::Compound(s) => {
                    for (sub_pos, shape) in s.shapes() {
                        self.render_shape(object, backend, &**shape, &(pos * sub_pos), color)
                    }
                }
                TypedShape::ConvexPolygon(s) => {
                    backend.draw_line_strip(object, s.points(), pos, Vector::splat(1.0), color, true)
                }
                /*
                 * Round shapes.
                 */
                TypedShape::RoundCuboid(s) => {
                    let vtx = s.to_polyline(self.style.border_subdivisions);
                    backend.draw_line_strip(object, &vtx, pos, Vector::splat(1.0), color, true)
                }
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
                TypedShape::Voxels(s) => {
                    let (vtx, idx) = s.to_polyline();
                    backend.draw_polyline(object, &vtx, &idx, pos, Vector::splat(1.0), color)
                }
                TypedShape::Custom(_) => {}
        */
    }
}
