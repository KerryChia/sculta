use std::{env, fs, process};

fn main() {
    if env::var("SCULTA_TEST_BLENDER_FAIL").is_ok_and(|value| !value.is_empty()) {
        eprintln!("Simulated Blender Python exception");
        process::exit(1);
    }

    let args: Vec<String> = env::args().collect();
    let python = args
        .windows(2)
        .find(|pair| pair[0] == "--python-expr")
        .map(|pair| pair[1].as_str())
        .expect("--python-expr argument");
    let marker = "save_as_mainfile(filepath=";
    let start = python.find(marker).expect("save_as_mainfile call") + marker.len();
    let output = parse_rust_string(&python[start..]);
    fs::write(output, "BLEND").expect("write fake .blend output");
}

fn parse_rust_string(input: &str) -> String {
    let mut chars = input.chars();
    assert_eq!(chars.next(), Some('"'));
    let mut output = String::new();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return output,
            '\\' => match chars.next().expect("escaped character") {
                '"' => output.push('"'),
                '\\' => output.push('\\'),
                'n' => output.push('\n'),
                'r' => output.push('\r'),
                't' => output.push('\t'),
                '0' => output.push('\0'),
                other => panic!("unsupported escape: \\{other}"),
            },
            other => output.push(other),
        }
    }
    panic!("unterminated Rust string");
}
