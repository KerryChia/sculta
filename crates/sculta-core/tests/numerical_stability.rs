//! Regression coverage for finite vectors whose squared norm overflows or underflows.

use sculta_core::math::Vec3;
use sculta_core::{AnalyticSurface, PolyMesh};

fn assert_rel_close(actual: f64, expected: f64) {
    assert!(
        actual.is_finite(),
        "expected finite {expected:e}, got {actual:e}"
    );
    let tolerance = expected.abs() * 1e-15;
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected:e}, got {actual:e}"
    );
}

fn triangle(scale: f64) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    let a = mesh.add_vert(Vec3::ZERO);
    let b = mesh.add_vert(Vec3::new(scale, 0.0, 0.0));
    let c = mesh.add_vert(Vec3::new(0.0, scale, 0.0));
    mesh.add_face(vec![a, b, c], 1, Some("triangle"));
    mesh
}

#[test]
fn normalization_handles_a_norm_larger_than_f64_max() {
    let n = Vec3::new(f64::MAX, f64::MAX, 0.0).normalized();
    assert_rel_close(n.x, 1.0 / 2.0_f64.sqrt());
    assert_rel_close(n.y, 1.0 / 2.0_f64.sqrt());
    assert_rel_close(n.z, 0.0);
    assert_rel_close(n.len(), 1.0);
}

#[test]
fn vec3_length_and_normalization_survive_extreme_finite_scales() {
    for scale in [1e-200, 1e-100, 1.0, 1e100, 1e200] {
        let v = Vec3::new(3.0 * scale, 4.0 * scale, 0.0);
        assert_rel_close(v.len(), 5.0 * scale);

        let n = v.normalized();
        assert_rel_close(n.x, 0.6);
        assert_rel_close(n.y, 0.8);
        assert_rel_close(n.z, 0.0);
        assert_rel_close(n.len(), 1.0);
    }
}

#[test]
fn face_normal_and_area_survive_extreme_finite_scales() {
    for scale in [1e-100, 1.0, 1e100] {
        let mesh = triangle(scale);
        let normal = mesh.face_normal(0);
        assert_rel_close(normal.x, 0.0);
        assert_rel_close(normal.y, 0.0);
        assert_rel_close(normal.z, 1.0);
        assert_rel_close(normal.len(), 1.0);
        assert_rel_close(mesh.face_area(0), 0.5 * scale * scale);
    }
}

#[test]
fn analytic_plane_normal_is_independent_of_input_scale() {
    for scale in [1e-200, 1e-100, 1.0, 1e100, 1e200] {
        let plane = AnalyticSurface::plane(Vec3::ZERO, Vec3::new(0.0, 0.0, scale));
        assert_rel_close(plane.signed_distance(Vec3::new(2.0, -3.0, 4.0)), 4.0);
        let normal = plane.unit_normal(Vec3::new(2.0, -3.0, 4.0));
        assert_rel_close(normal.x, 0.0);
        assert_rel_close(normal.y, 0.0);
        assert_rel_close(normal.z, 1.0);
    }
}
