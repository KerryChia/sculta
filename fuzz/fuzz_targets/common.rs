#![allow(dead_code)] // Each fuzz target links only its own format checker.

use sculta_core::PolyMesh;

pub fn check_obj(data: &[u8]) {
    assert_mesh_safe("OBJ", sculta_core::import::read_obj_bytes(data));
}

pub fn check_stl(data: &[u8]) {
    assert_mesh_safe("STL", sculta_core::import::read_stl_bytes(data));
}

pub fn check_glb(data: &[u8]) {
    assert_mesh_safe("GLB", sculta_core::import::read_glb_bytes(data));
}

fn assert_mesh_safe(format: &str, result: Result<PolyMesh, String>) {
    match result {
        Ok(mesh) => {
            assert!(
                !mesh.verts.is_empty(),
                "{format} returned an empty vertex set"
            );
            assert!(
                !mesh.faces.is_empty(),
                "{format} returned an empty face set"
            );
            for (vertex_index, vertex) in mesh.verts.iter().enumerate() {
                assert!(
                    vertex.is_finite(),
                    "{format} vertex {vertex_index} is non-finite: {vertex:?}"
                );
            }
            for (face_index, face) in mesh.faces.iter().enumerate() {
                assert!(
                    face.verts.len() >= 3,
                    "{format} face {face_index} has {} vertices",
                    face.verts.len()
                );
                for &vertex_index in &face.verts {
                    assert!(
                        vertex_index < mesh.verts.len(),
                        "{format} face {face_index} index {vertex_index} is out of bounds ({} vertices)",
                        mesh.verts.len()
                    );
                }
            }
        }
        Err(error) => assert!(
            !error.trim().is_empty(),
            "{format} returned an empty error message"
        ),
    }
}
