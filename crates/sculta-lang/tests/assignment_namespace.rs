use sculta_core::Scene;
use sculta_lang::{eval_script, Dialect};

#[test]
fn scalar_assignment_replaces_same_named_part() {
    let mut scene = Scene::new();
    eval_script(
        &mut scene,
        Dialect::Pipe,
        "a = box(1, 1, 1)\na = 7\nb = box(a, 1, 1)",
    )
    .unwrap();

    assert_eq!(scene.part_names(), ["b"]);
    assert_eq!(scene.get_scalar("a"), Some(7.0));
    assert!((scene.get_part("b").unwrap().aabb().size().x - 7.0).abs() < 1e-9);
}

#[test]
fn scalar_replacement_persists_across_evaluations() {
    let mut scene = Scene::new();
    eval_script(&mut scene, Dialect::Pipe, "a = box(1, 1, 1)").unwrap();
    eval_script(&mut scene, Dialect::Pipe, "a = 7").unwrap();

    assert!(scene.part_names().is_empty());
    assert_eq!(scene.get_scalar("a"), Some(7.0));

    eval_script(&mut scene, Dialect::Pipe, "b = box(a, 1, 1)").unwrap();
    assert_eq!(scene.part_names(), ["b"]);
}

#[test]
fn failed_eval_restores_part_replaced_by_scalar() {
    let mut scene = Scene::new();
    eval_script(&mut scene, Dialect::Pipe, "a = box(2, 2, 2)").unwrap();

    let err = eval_script(&mut scene, Dialect::Pipe, "a = 7\nbad = box(-1, 1, 1)").unwrap_err();

    assert!(err.contains("box requires finite dimensions"), "{err}");
    assert_eq!(scene.part_names(), ["a"]);
    assert_eq!(scene.get_scalar("a"), None);
    assert!((scene.get_part("a").unwrap().aabb().size().x - 2.0).abs() < 1e-9);
}

#[test]
fn mesh_assignment_still_replaces_same_named_scalar() {
    let mut scene = Scene::new();
    eval_script(&mut scene, Dialect::Pipe, "a = 7\na = box(2, 2, 2)").unwrap();

    assert_eq!(scene.part_names(), ["a"]);
    assert_eq!(scene.get_scalar("a"), None);
}
