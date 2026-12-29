use std::process::Command;
#[test]
fn starting_values_are_optional_even_with_flags() {
    for args in [
        vec!["--json"],
        vec!["island", "--json"],
        vec!["island", "20261205", "--json"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_rustcity-live"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let json = String::from_utf8(output.stdout).unwrap();
        assert!(json.contains(r#""home":{"id":130,"cash":15368"#));
    }
}
