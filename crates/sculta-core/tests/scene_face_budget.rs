use sculta_core::instancing::Trs;
use sculta_core::math::Vec3;
use sculta_core::primitives::make_box;
use sculta_core::Scene;

#[test]
fn scene_wide_face_budget_rejects_new_parts_without_mutating_state() {
    let mut scene = Scene::new();
    scene.max_total_faces = 10;
    scene.add_box("first", 1.0, 1.0, 1.0, Vec3::ZERO).unwrap();
    assert_eq!(scene.total_faces(), 6);

    let revision = scene.revision();
    let err = scene
        .add_box("second", 1.0, 1.0, 1.0, Vec3::X)
        .unwrap_err()
        .to_string();
    assert!(err.contains("total face"), "{err}");
    assert_eq!(scene.part_names(), vec!["first"]);
    assert_eq!(scene.total_faces(), 6);
    assert_eq!(scene.revision(), revision);
}

#[test]
fn scene_wide_face_budget_accounts_for_replaced_parts() {
    let mut scene = Scene::new();
    scene.max_total_faces = 12;
    scene.add_box("first", 1.0, 1.0, 1.0, Vec3::ZERO).unwrap();
    scene.add_box("second", 1.0, 1.0, 1.0, Vec3::X).unwrap();
    assert_eq!(scene.total_faces(), 12);

    // Replacing an existing part must subtract its old faces before checking the budget.
    scene.add_box("second", 2.0, 1.0, 1.0, Vec3::X).unwrap();
    assert_eq!(scene.total_faces(), 12);
}

#[test]
fn scene_wide_face_budget_counts_expanded_instances() {
    let mut scene = Scene::new();
    scene.max_total_faces = 10;
    let err = scene
        .add_instances(
            "copies",
            make_box(1.0, 1.0, 1.0, 1),
            vec![Trs::IDENTITY, Trs::IDENTITY],
            None,
        )
        .unwrap_err()
        .to_string();
    assert!(err.contains("total face"), "{err}");
    assert_eq!(scene.total_instance_count(), 0);
    assert_eq!(scene.total_expanded_faces(), 0);
}
