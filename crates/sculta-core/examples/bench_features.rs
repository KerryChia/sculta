use sculta_core::{features::extract_features, primitives::make_icosphere};
use std::time::Instant;

fn main() {
    let mesh = make_icosphere(10.0, 6, 1);
    eprintln!("benchmark mesh: {} verts, {} faces", mesh.verts.len(), mesh.faces.len());
    for _ in 0..2 { std::hint::black_box(extract_features(std::hint::black_box(&mesh))); }
    let mut samples = Vec::new();
    for _ in 0..9 {
        let start = Instant::now();
        let features = extract_features(std::hint::black_box(&mesh));
        samples.push(start.elapsed());
        std::hint::black_box(features);
    }
    samples.sort();
    println!("median={:?} min={:?} max={:?}", samples[4], samples[0], samples[8]);
    println!("{}", serde_json::to_string(&extract_features(&mesh)).expect("serialize features"));
}
