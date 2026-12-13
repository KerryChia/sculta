use sculta_core::Scene;
use sculta_lang::{eval_script, Dialect};

fn num(expr: &str) -> f64 {
    let mut scene = Scene::new();
    eval_script(&mut scene, Dialect::Pipe, &format!("v = {expr}"))
        .unwrap_or_else(|e| panic!("{expr}: {e}"));
    scene
        .get_scalar("v")
        .unwrap_or_else(|| panic!("{expr}: no scalar"))
}

#[test]
fn math_builtins_match_libm_bit_for_bit() {
    let cases: &[(&str, f64)] = &[
        ("sin(-5.16188464127481)", libm::sin(-5.16188464127481)),
        ("cos(-5.290914550423622)", libm::cos(-5.290914550423622)),
        ("tan(0.5129886723469703)", libm::tan(0.5129886723469703)),
        ("asin(0.5129886723469703)", libm::asin(0.5129886723469703)),
        ("acos(0.5129886723469703)", libm::acos(0.5129886723469703)),
        ("atan(0.5129886723469703)", libm::atan(0.5129886723469703)),
        (
            "atan2(-3.115714667364955, -0.23533619474619627)",
            libm::atan2(-3.115714667364955, -0.23533619474619627),
        ),
        ("pow(0.374, 0.242)", libm::pow(0.374, 0.242)),
    ];
    for (expr, want) in cases {
        let got = num(expr);
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "{expr} = {got:?}, libm = {want:?}"
        );
    }
}

#[test]
fn math_builtins_keep_domain_and_finite_result_checks() {
    for expr in ["asin(2)", "acos(-2)"] {
        let mut scene = Scene::new();
        let err = eval_script(&mut scene, Dialect::Pipe, &format!("v = {expr}")).unwrap_err();
        assert!(
            err.contains("non-finite numeric result (NaN)"),
            "{expr}: {err}"
        );
    }
    for (expr, result) in [
        ("pow(-8, 1 / 3)", "NaN"),
        ("pow(0, -1)", "inf"),
        ("pow(10, 400)", "inf"),
    ] {
        let mut scene = Scene::new();
        let err = eval_script(&mut scene, Dialect::Pipe, &format!("v = {expr}")).unwrap_err();
        assert_eq!(
            err,
            format!("line 1: pow(): non-finite numeric result ({result})")
        );
    }
    assert_eq!(num("pow(-0.0, 1)").to_bits(), 0.0_f64.to_bits());
}
