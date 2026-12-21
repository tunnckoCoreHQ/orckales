use std::path::Path;
use std::process::Command;

fn lint(manifest: &Path) -> std::process::Output {
    let lints = Path::new(env!("CARGO_MANIFEST_DIR")).join("../orckales-lints");

    Command::new(env!("CARGO_BIN_EXE_cargo-orckales"))
        .args(["orckales", "lint", "--manifest-path"])
        .arg(manifest)
        .arg("--lints")
        .arg(lints)
        .output()
        .expect("the binary runs")
}

#[test]
#[ignore = "needs cargo-dylint, dylint-link, and the nightly toolchain of the lints"]
fn a_plain_test_in_an_oracle_file_fails_the_lint() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let weak = lint(&root.join("tests/fixtures/weak/Cargo.toml"));
    let report = String::from_utf8_lossy(&weak.stderr);
    assert_eq!(weak.status.code(), Some(1), "{report}");
    assert!(report.contains("orckales_unit_test"), "{report}");
    assert!(report.contains("label_oracle.rs"), "{report}");

    let clean = lint(&root.join("../../Cargo.toml"));
    assert_eq!(
        clean.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
}

#[test]
#[ignore = "needs cargo-dylint, dylint-link, and the nightly toolchain of the lints"]
fn the_root_package_of_a_workspace_does_not_hide_a_member_from_the_lint() {
    let workspace = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| {
        let path = workspace.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "Cargo.toml",
        "[package]\nname = \"root\"\nedition = \"2024\"\n\n[workspace]\nmembers = [\"member\"]\n",
    );
    write("src/lib.rs", "");
    write(
        "member/Cargo.toml",
        "[package]\nname = \"member\"\nedition = \"2024\"\n",
    );
    write("member/src/lib.rs", "");
    write(
        "member/tests/member_oracle.rs",
        "macro_rules! oracle_property { () => {}; }\noracle_property!();\n\n#[test]\nfn plain() {}\n",
    );

    let output = lint(&workspace.path().join("Cargo.toml"));

    let report = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{report}");
    assert!(report.contains("orckales_unit_test"), "{report}");
    assert!(report.contains("member_oracle.rs"), "{report}");
}
