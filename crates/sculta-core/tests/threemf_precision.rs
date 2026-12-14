use sculta_core::export::{write_3mf_bytes_with_unit, write_scene_3mf_bytes_with_unit};
use sculta_core::primitives::make_box;
use sculta_core::Unit;

fn model_xml(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn vertex_coords(xml: &str) -> Vec<[f64; 3]> {
    xml.split("<vertex ")
        .skip(1)
        .map(|vertex| {
            let mut coords = [0.0; 3];
            for (axis, slot) in [('x', 0), ('y', 1), ('z', 2)] {
                let key = format!("{axis}=\"");
                let start = vertex.find(&key).expect("vertex axis attribute") + key.len();
                let end = start + vertex[start..].find('"').expect("closing quote");
                coords[slot] = vertex[start..end].parse().expect("finite coordinate");
            }
            coords
        })
        .collect()
}

fn assert_coords_preserved(bytes: &[u8], expected: &[[f64; 3]]) {
    let actual = vertex_coords(&model_xml(bytes));
    assert_eq!(actual.len(), expected.len());
    for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        assert_eq!(
            actual, expected,
            "3MF vertex {index} was quantized: actual={actual:?}, expected={expected:?}"
        );
    }
}

#[test]
fn threemf_preserves_submicron_model_coordinates() {
    let mesh = make_box(2.0e-7, 3.0e-7, 4.0e-7, 1);
    let expected: Vec<_> = mesh.verts.iter().map(|v| v.to_array()).collect();

    let bytes = write_3mf_bytes_with_unit(&mesh, Unit::Meter).unwrap();
    assert_coords_preserved(&bytes, &expected);
}

#[test]
fn scene_threemf_preserves_submicron_component_coordinates() {
    let first = make_box(2.0e-7, 3.0e-7, 4.0e-7, 1);
    let mut second = make_box(5.0e-7, 6.0e-7, 7.0e-7, 2);
    for vertex in &mut second.verts {
        vertex.x += 1.0e-6;
    }
    let mut expected: Vec<_> = first.verts.iter().map(|v| v.to_array()).collect();
    expected.extend(second.verts.iter().map(|v| v.to_array()));

    let bytes =
        write_scene_3mf_bytes_with_unit(&[("tiny-a", &first), ("tiny-b", &second)], Unit::Meter)
            .unwrap();
    assert_coords_preserved(&bytes, &expected);
}

#[test]
fn ordinary_coordinates_keep_compact_fixed_precision() {
    let mesh = make_box(1.25, 2.5, 3.75, 1);
    let bytes = write_3mf_bytes_with_unit(&mesh, Unit::Meter).unwrap();
    let xml = model_xml(&bytes);
    assert!(xml.contains("x=\"0.625000\""), "{xml}");
    assert!(xml.contains("y=\"1.250000\""), "{xml}");
    assert!(xml.contains("z=\"1.875000\""), "{xml}");
}
