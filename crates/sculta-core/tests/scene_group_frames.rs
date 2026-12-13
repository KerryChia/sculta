//! Regression coverage for preserving imported group frames across world-space remapping.

use sculta_core::export::write_glb_bytes;
use sculta_core::import::read_glb_parts;
use sculta_core::math::Vec3;
use sculta_core::primitives::make_box;
use sculta_core::Scene;
use serde_json::{json, Value};

fn glb_with_json(doc: &Value, bin: &[u8]) -> Vec<u8> {
    let mut json_bytes = serde_json::to_vec(doc).expect("test document serializes");
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }
    let mut out = Vec::new();
    out.extend_from_slice(&0x4654_6C67u32.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&((12 + 8 + json_bytes.len() + 8 + bin.len()) as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F_534Au32.to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E_4942u32.to_le_bytes());
    out.extend_from_slice(bin);
    out
}

fn glb_json(bytes: &[u8]) -> Value {
    let len = u32::from_le_bytes(bytes[12..16].try_into().expect("JSON chunk length")) as usize;
    serde_json::from_slice(&bytes[20..20 + len]).expect("GLB JSON")
}

fn node<'a>(doc: &'a Value, name: &str) -> &'a Value {
    doc["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .find(|node| node["name"] == name)
        .expect("named node")
}

fn rotated_parent_fixture() -> Vec<u8> {
    // Start with a valid asymmetric box, then wrap its mesh node in a rigid parent
    // rotated 90 degrees around glTF Y and translated along X.
    let box_glb = write_glb_bytes(&make_box(2.0, 4.0, 6.0, 1), true).expect("box GLB");
    let mut doc = glb_json(&box_glb);
    let json_len = u32::from_le_bytes(box_glb[12..16].try_into().expect("JSON length")) as usize;
    let bin_offset = 20 + json_len;
    let bin_len = u32::from_le_bytes(
        box_glb[bin_offset..bin_offset + 4]
            .try_into()
            .expect("BIN length"),
    ) as usize;
    let bin = &box_glb[bin_offset + 8..bin_offset + 8 + bin_len];

    let mut child = doc["nodes"][0].clone();
    let child = child.as_object_mut().expect("mesh node");
    child.remove("matrix");
    child.remove("translation");
    child.remove("rotation");
    child.remove("scale");
    child.insert("name".into(), json!("panel"));

    let s = std::f64::consts::FRAC_1_SQRT_2;
    doc["nodes"] = json!([
        {
            "name": "rig",
            "translation": [10.0, 0.0, 0.0],
            "rotation": [0.0, s, 0.0, s],
            "children": [1]
        },
        child
    ]);
    doc["scenes"][0]["nodes"] = json!([0]);
    glb_with_json(&doc, bin)
}

fn scene_with_rotated_parent() -> Scene {
    let mut scene = Scene::new();
    scene.insert_asset("rotated.glb", rotated_parent_fixture());
    let names = scene
        .import_glb_scene("rotated.glb", Some(true), true)
        .expect("import rotated group");
    assert_eq!(names, ["panel"]);
    scene
}

fn assert_reexported_geometry(scene: &Scene, yup: bool) {
    let expected = scene
        .placed_nodes()
        .next()
        .expect("placed panel")
        .world_mesh();
    let expected_bb = expected.aabb();
    let exported = scene
        .export_scene_glb_bytes(yup)
        .expect("re-export mapped group");
    let parts = read_glb_parts(&exported, Some(yup)).expect("re-import exported scene");
    assert_eq!(parts.len(), 1);
    let actual_bb = parts[0].1.aabb();
    assert!(
        (actual_bb.center() - expected_bb.center()).len() < 1e-5,
        "{yup:?}: mapped world center changed from {:?} to {:?}",
        expected_bb.center(),
        actual_bb.center()
    );
    assert!(
        ((actual_bb.max - actual_bb.min) - (expected_bb.max - expected_bb.min)).len() < 1e-5,
        "{yup:?}: mapped world size changed from {:?} to {:?}",
        expected_bb.max - expected_bb.min,
        actual_bb.max - actual_bb.min
    );
}

#[test]
fn world_mapping_updates_imported_group_origin_before_reexport() {
    let scene = scene_with_rotated_parent();
    let mapped = scene.map_world_vertices(|point| point + Vec3::new(100.0, 0.0, 0.0));

    for yup in [true, false] {
        let doc = glb_json(&mapped.export_scene_glb_bytes(yup).unwrap());
        assert!(
            (node(&doc, "rig")["translation"][0].as_f64().unwrap() - 110.0).abs() < 1e-5,
            "{yup:?}: mapped group origin stayed at {}",
            node(&doc, "rig")["translation"]
        );
        assert_reexported_geometry(&mapped, yup);
    }
}

#[test]
fn world_mapping_rotates_imported_group_frame() {
    let scene = scene_with_rotated_parent();
    let mapped = scene.map_world_vertices(|point| Vec3::new(-point.y, point.x, point.z));
    let doc = glb_json(&mapped.export_scene_glb_bytes(false).unwrap());
    let rig = node(&doc, "rig");
    assert!((rig["translation"][0].as_f64().unwrap()).abs() < 1e-5);
    assert!((rig["translation"][1].as_f64().unwrap() - 10.0).abs() < 1e-5);
    let rotation = rig["rotation"].as_array().expect("mapped group rotation");
    assert!(
        rotation[2].as_f64().unwrap().abs() > 0.999 && rotation[3].as_f64().unwrap().abs() < 1e-6,
        "{rotation:?}"
    );
    assert_reexported_geometry(&mapped, false);
}

#[test]
fn world_scaling_keeps_group_pivot_without_emitting_parent_scale() {
    let scene = scene_with_rotated_parent();
    let mapped = scene.map_world_vertices(|point| point * 1000.0);
    let doc = glb_json(&mapped.export_scene_glb_bytes(false).unwrap());
    let rig = node(&doc, "rig");
    assert!((rig["translation"][0].as_f64().unwrap() - 10_000.0).abs() < 1e-4);
    assert!(
        rig.get("scale").is_none(),
        "baked geometry must not be scaled twice"
    );
    assert_reexported_geometry(&mapped, false);
}

#[test]
fn non_rigid_world_mapping_keeps_mapped_origin_with_neutral_group_axes() {
    let scene = scene_with_rotated_parent();
    let mapped = scene.map_world_vertices(|point| Vec3::new(point.x + point.y, point.y, point.z));
    let doc = glb_json(&mapped.export_scene_glb_bytes(false).unwrap());
    let rig = node(&doc, "rig");
    assert!((rig["translation"][0].as_f64().unwrap() - 10.0).abs() < 1e-5);
    assert!(
        rig.get("rotation").is_none(),
        "sheared frame must use neutral axes"
    );
    assert_reexported_geometry(&mapped, false);
}
