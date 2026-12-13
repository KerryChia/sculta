//! Regression tests for analytic metadata during sculta-print scene transforms.

use sculta_core::analytic::AnalyticSurface;
use sculta_core::{Scene, Unit};
use sculta_lang::{eval_script, Dialect};
use sculta_print::{
    export_step_mm_bytes, get_material, get_printer, scale_scene_to_mm, DfmOptions, LoadedGeometry,
    LoadedInput,
};

#[test]
fn millimetre_scaling_updates_analytic_surface_dimensions() {
    let mut scene = Scene::new();
    eval_script(
        &mut scene,
        Dialect::Pipe,
        "units(\"m\")\npart = cyl(0.01, 0.02, segs=32)",
    )
    .expect("evaluate metre cylinder");

    let scaled = scale_scene_to_mm(&scene, 1000.0);
    assert_eq!(scaled.unit, Unit::Millimeter);
    let part = scaled.get_part("part").expect("scaled cylinder");
    let size = part.aabb().size();
    assert!((size.x - 20.0).abs() < 1e-6, "x size: {}", size.x);
    assert!((size.y - 20.0).abs() < 1e-6, "y size: {}", size.y);
    assert!((size.z - 20.0).abs() < 1e-6, "z size: {}", size.z);

    let cylinder = part
        .surfaces
        .iter()
        .find_map(|surface| match surface {
            AnalyticSurface::Cylinder { radius, .. } => Some(*radius),
            _ => None,
        })
        .expect("analytic cylinder surface");
    assert!(
        (cylinder - 10.0).abs() < 1e-9,
        "expected 10 mm analytic radius, got {cylinder}"
    );

    let step = String::from_utf8(export_step_mm_bytes(part).expect("export scaled STEP"))
        .expect("STEP UTF-8");
    let cylinder_entity = step
        .lines()
        .find(|line| line.contains("CYLINDRICAL_SURFACE"))
        .expect("STEP cylindrical surface");
    assert!(
        cylinder_entity.contains(",10.0000000000);"),
        "scaled STEP must use the transformed 10 mm radius: {cylinder_entity}"
    );
}

#[test]
fn auto_orientation_rotates_analytic_plane_normals_with_vertices() {
    let mut scene = Scene::new();
    eval_script(
        &mut scene,
        Dialect::Pipe,
        "units(\"mm\")\npart = box(10, 20, 30) | rot(17, 11, 23)",
    )
    .expect("evaluate rotated box");
    let input = LoadedInput {
        source_label: "rotated_box".into(),
        is_sculta_source: true,
        mesh_unit: Some(Unit::Millimeter),
        geometry: LoadedGeometry::Scene(scene),
    };

    let (oriented, result) = input
        .auto_orient_mm(
            get_printer("bambu_p1s").expect("printer"),
            get_material("PLA").expect("material"),
            &DfmOptions::default(),
        )
        .expect("auto-orient scene");
    assert!(result.rotated_from_input);

    let LoadedGeometry::Scene(scene) = &oriented.geometry else {
        panic!("expected oriented scene");
    };
    let part = scene.get_part("part").expect("oriented box");
    let mut checked = 0;
    for (face_idx, face) in part.faces.iter().enumerate() {
        let Some(surface_ref) = face.surface else {
            continue;
        };
        let Some(AnalyticSurface::Plane { normal, .. }) =
            part.surfaces.get(surface_ref.id as usize)
        else {
            continue;
        };
        let face_normal = part.face_normal(face_idx);
        let alignment = normal.normalized().dot(face_normal).abs();
        assert!(
            (alignment - 1.0).abs() < 1e-6,
            "analytic plane normal {normal:?} does not match transformed face normal {face_normal:?}"
        );
        checked += 1;
    }
    assert!(
        checked >= 6,
        "expected analytic box planes, checked {checked}"
    );
}
