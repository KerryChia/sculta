use sculta_core::features::extract_features;
use sculta_core::primitives::{make_cylinder, make_icosphere};

#[test]
fn dense_sphere_symmetry_uses_indexed_surface_fallback() {
    let mesh = make_icosphere(2.0, 5, 1);
    assert!(mesh.faces.len() > 1_000);
    let features = extract_features(&mesh);
    assert_eq!(features.symmetry, [true, true, true]);
}

#[test]
fn short_cylinders_are_not_rejected_by_sphere_band_prefilter() {
    for (rx, ry, rz) in [(0.0, 0.0, 0.0), (17.0, -29.0, 41.0)] {
        let mut mesh = make_cylinder(1.0, 0.1, 32, 1);
        mesh.rotate_deg(rx, ry, rz);
        let features = extract_features(&mesh);
        let cylinder = features
            .cylinders
            .iter()
            .find(|c| c.kind == "boss" && (c.radius - 1.0).abs() < 1e-3)
            .unwrap_or_else(|| panic!("missing short cylinder for rotation {rx},{ry},{rz}: {:?}", features.cylinders));
        assert!((cylinder.height - 0.1).abs() < 1e-3);
        assert!((cylinder.arc_deg - 360.0).abs() < 1.0);
    }
}
