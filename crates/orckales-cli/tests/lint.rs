//! `cargo orckales lint`, through the real binary. This test needs the
//! nightly toolchain of the lints, `cargo-dylint`, and `dylint-link`, so
//! `cargo test` does not run it: `cargo test -p orckales-cli -- --ignored`.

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
