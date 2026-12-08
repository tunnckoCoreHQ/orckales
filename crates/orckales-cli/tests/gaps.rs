//! `cargo orckales gaps`, through the real binary, on a crate whose oracles
//! are weak on purpose. These tests need `cargo-mutants` on the path.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .join("Cargo.toml")
}

fn gaps(arguments: &[&str], out: &Path) -> Output {
    gaps_of("weak", arguments, out)
}

fn gaps_of(fixture_name: &str, arguments: &[&str], out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-orckales"))
        .args(["orckales", "gaps", "--manifest-path"])
        .arg(fixture(fixture_name))
        .arg("--out")
        .arg(out)
        .args(arguments)
        .output()
        .expect("the binary runs")
}

fn lines(output: &Output) -> Vec<String> {
    String::from_utf8(output.stdout.clone())
        .expect("the output is text")
        .lines()
        .map(str::to_string)
        .collect()
}

fn has(lines: &[String], start: &str) -> bool {
    lines.iter().any(|line| line.starts_with(start))
}

#[track_caller]
fn assert_lines(lines: &[String], starts: &[&str]) {
    for start in starts {
        assert!(
            has(lines, start),
            "no line starts with \"{start}\" in:\n{}",
            lines.join("\n")
        );
    }
}

/// The class and the first law of the mutant whose change is `change`.
fn mutant<'a>(results: &'a serde_json::Value, change: &str) -> &'a serde_json::Value {
    results["mutants"]
        .as_array()
        .expect("the mutants are a list")
        .iter()
        .find(|mutant| mutant["change"] == change)
        .unwrap_or_else(|| panic!("no mutant \"{change}\""))
}

#[test]
fn the_gap_check_names_each_weakness_of_the_fixture() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps(&["--timeout", "8", "--deny-gaps"], out.path());
    let lines = lines(&output);

    // The run completes, and `--deny-gaps` turns its gaps into exit code 1.
    assert_eq!(output.status.code(), Some(1), "{}", lines.join("\n"));
    assert_lines(
        &lines,
        &[
            "orckales: config package orckales-weak, seed 1869767531, out ",
            "orckales: baseline pass tests/parcel_oracle.rs: 1 properties, ",
            "orckales: baseline fail tests/label_oracle.rs: 1 of 1 properties fail",
            "  failing: label-text | fixed seed 1",
            "  law: label text",
            "  counterexample: 0",
            "  replay: cargo test -p orckales-weak -- --exact label_text",
            "orckales: baseline 1 of 4 oracle files failed (provisional)",
            "orckales: note unowned src/parcel.rs#cents L",
            "orckales: blocked src/label.rs#label L",
            "orckales: progress 1/",
            "orckales: legend not-observed: ",
            "orckales: legend not-judged: ",
            "orckales: legend extra-work: ",
            "orckales: legend crashed: ",
            "orckales: legend timeout: ",
            "orckales: legend blocked: ",
            "orckales: function src/parcel.rs#fee",
            "orckales: gap not-observed L",
        ],
    );
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with("orckales: done completed, "),
        "{:?}",
        lines.last()
    );
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("orckales: summary ") && line.ends_with("(provisional)"))
    );

    let results: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.path().join("results.json")).unwrap())
            .unwrap();
    assert_eq!(results["provisional"], true);
    assert_eq!(results["seed"], 1869767531u64);

    // A law rejects the change, and the result names the law.
    let killed = mutant(&results, "replace fee -> u64 with 0");
    assert_eq!(killed["class"], "killed");
    assert_eq!(killed["rejections"][0]["property"], "parcel-fee");
    assert_eq!(killed["rejections"][0]["law"], "fee");

    // No history is a heavy parcel, so nothing runs the changed code.
    assert_eq!(
        mutant(&results, "replace + with * in fee")["class"],
        "not-observed"
    );
    // The driver records `signature`, and no law compares it.
    assert_eq!(
        mutant(&results, "replace signature -> bool with true")["class"],
        "not-judged"
    );
    // The same prices for the work of a sort, and no work bound.
    let slower = mutant(&results, "replace in_order -> bool with false");
    assert_eq!(slower["class"], "extra-work");
    assert!(
        slower["message"]
            .as_str()
            .unwrap()
            .contains("Declare `work: Some(")
    );
    // The check passes a trace with no width, so the panic breaks no law.
    assert_eq!(
        mutant(&results, "replace /= with *= in width")["class"],
        "crashed"
    );
    // The loop of `width` does not end.
    assert_eq!(
        mutant(&results, "replace > with >= in width")["class"],
        "timeout"
    );
    // The owner fails with no mutant active.
    let blocked = mutant(&results, "replace label -> String with String::new()");
    assert_eq!(blocked["class"], "blocked");
    assert_eq!(blocked["owners"][0], "label-text");

    let unowned = results["unowned"].as_array().unwrap();
    assert!(!unowned.is_empty());
    assert!(unowned.iter().all(|mutant| mutant["function"] == "cents"));

    let summary = std::fs::read_to_string(out.path().join("summary.md")).unwrap();
    for heading in [
        "## Gaps",
        "### `src/parcel.rs#fee`",
        "## First law to reject, by law",
        "## Unowned mutants",
    ] {
        assert!(summary.contains(heading), "no \"{heading}\" in summary.md");
    }
    assert!(summary.contains("| `parcel-fee` | fee | "));
}

#[test]
fn a_run_with_gaps_exits_with_0_unless_gaps_are_denied() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps(&["--source", "src/label.rs"], out.path());
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(0), "{}", lines.join("\n"));
    assert_lines(
        &lines,
        &[
            "orckales: blocked src/label.rs#label L",
            "orckales: gap blocked L",
        ],
    );
    assert!(!has(&lines, "orckales: progress "));
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with("orckales: done completed, 2 gaps, report ")
    );
}

#[test]
fn a_package_that_does_not_exist_is_refused() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps(&["-p", "nothing"], out.path());

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        lines(&output),
        [
            "orckales: refused the workspace has no package named nothing",
            "orckales: fix name one of: orckales-weak",
            "orckales: done refused",
        ]
    );
}

#[test]
fn a_property_that_does_not_exist_is_refused() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps(&["--property", "nothing"], out.path());
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(2));
    assert_lines(
        &lines,
        &[
            "orckales: refused --property names \"nothing\", which is not a property of package orckales-weak",
            "orckales: fix name one of: label-text, parcel-fee, prices-in-order, reference-width",
        ],
    );
    assert_eq!(lines.last().unwrap(), "orckales: done refused");
}

#[test]
fn an_argument_that_does_not_exist_is_refused_with_the_same_lines() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps(&["--nothing"], out.path());
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(2));
    assert_lines(
        &lines,
        &[
            "orckales: refused ",
            "orckales: fix run `cargo orckales gaps --help`",
        ],
    );
    assert_eq!(lines.last().unwrap(), "orckales: done refused");
}

#[test]
fn a_package_that_does_not_build_in_the_copy_of_cargo_mutants_is_an_error() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps_of("outside", &["--deny-gaps"], out.path());
    let lines = lines(&output);

    // Every mutant is unviable there. That is not a result with no gap.
    assert_eq!(output.status.code(), Some(3), "{}", lines.join("\n"));
    assert_lines(
        &lines,
        &[
            "orckales: baseline all 1 oracle files pass",
            "orckales: error no mutant was tested: the package does not build in the copy",
        ],
    );
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with("orckales: done error, log ")
    );
    assert!(!has(&lines, "orckales: summary "));

    let log = std::fs::read_to_string(out.path().join("error.log")).unwrap();
    assert!(log.contains("greeting.txt"), "{log}");
}

#[test]
fn a_source_that_is_not_a_file_of_the_package_is_refused() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps(&["--source", "src/nothing.rs", "--deny-gaps"], out.path());
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(2), "{}", lines.join("\n"));
    assert_lines(
        &lines,
        &[
            "orckales: refused --source names src/nothing.rs, which is not a file of package orckales-weak",
            "orckales: fix write the path relative to the package, such as src/lib.rs",
        ],
    );
    assert_eq!(lines.last().unwrap(), "orckales: done refused");
}

#[test]
fn only_the_tests_of_its_owners_judge_a_mutant() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps_of("scoped", &["--timeout", "8", "--deny-gaps"], out.path());
    let lines = lines(&output);
    let read = |file: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(out.path().join(file)).unwrap()).unwrap()
    };
    let results = read("results.json");

    // With `is_zero` always false, `steps` never ends. Two properties
    // answer for `is_zero`: the one that owns its file, and the one that
    // owns `steps`, which calls it. The test of the second runs without
    // end, and the law of the first still rejects the mutant.
    let endless = mutant(&results, "replace is_zero -> bool with false");
    assert_eq!(
        endless["owners"],
        serde_json::json!(["steps-count", "zero-is-zero"])
    );
    assert_eq!(endless["class"], "killed", "{}", lines.join("\n"));
    assert_eq!(endless["rejections"][0]["property"], "zero-is-zero");
    assert!(!has(&lines, "orckales: gap timeout"));

    // The driver of `twice-doubles` calls `steps` and does not own it, so
    // its test would not end under that mutant either. Its run of
    // cargo-mutants, the second of three, holds the mutants of `twice` only.
    let of_twice = read("mutants/2/mutants.out/mutants.json");
    let names: Vec<&str> = of_twice
        .as_array()
        .unwrap()
        .iter()
        .map(|mutant| mutant["name"].as_str().unwrap())
        .collect();
    assert!(!names.is_empty());
    assert!(names.iter().all(|name| name.contains("twice")), "{names:?}");
}

/// The gap check with its output in a pipe, and the lines it wrote before
/// the reader closed the pipe.
#[cfg(target_os = "linux")]
#[test]
fn a_reader_that_goes_away_stops_the_run_and_its_child_processes() {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let out = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cargo-orckales"))
        .args(["orckales", "gaps", "--manifest-path"])
        .arg(fixture("weak"))
        .arg("--out")
        .arg(out.path())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the binary runs");

    // Read one line, as `head -1` does, then close the pipe.
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    drop(reader);
    assert!(first.starts_with("orckales: config "), "{first}");

    // 128 + SIGPIPE, and not the 101 of a panic.
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(141));

    // The children of the run name its output directory in their arguments.
    let marker = out.path().to_string_lossy().to_string();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let left: Vec<String> = std::fs::read_dir("/proc")
            .unwrap()
            .filter_map(|entry| std::fs::read(entry.ok()?.path().join("cmdline")).ok())
            .map(|arguments| String::from_utf8_lossy(&arguments).replace('\0', " "))
            .filter(|arguments| arguments.contains(&marker))
            .collect();
        if left.is_empty() {
            break;
        }

        assert!(Instant::now() < deadline, "still running: {left:?}");
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn ownership_follows_calls_and_hidden_or_probe_only_code_is_named() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps_of("calls", &["--deny-gaps"], out.path());
    let lines = lines(&output);
    let results: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.path().join("results.json")).unwrap())
            .unwrap();

    // The property owns `src/cart.rs#total` only. `total` calls `subtotal`
    // in its file and `round` in another file, so it answers for both.
    for change in [
        "replace total -> u64 with 0",
        "replace subtotal -> u64 with 0",
        "replace round -> u64 with 0",
        "replace % with + in round",
    ] {
        let reached = mutant(&results, change);
        assert_eq!(reached["class"], "killed", "{change}");
        assert_eq!(reached["owners"], serde_json::json!(["cart-total"]));
    }

    // The file of `round` is checked without a `--source`, and a function
    // there that `total` does not reach has no owner.
    assert_lines(
        &lines,
        &[
            "orckales: note unowned src/money.rs#double L",
            // The arguments of `work::add` change no behavior.
            "orckales: note 2 mutants of probe-only code are left out",
            // `tax` is owned through the call, and an attribute hides it.
            "orckales: excluded src/cart.rs#tax L17 ",
            "orckales: legend excluded: ",
            "orckales: gap excluded L17 ",
        ],
    );
    assert!(
        results["mutants"]
            .as_array()
            .unwrap()
            .iter()
            .all(|mutant| mutant["change"] != "replace + with - in total"),
        "a mutant of a work count was judged"
    );

    // The hidden code is the one gap, and `--deny-gaps` makes it exit code 1.
    assert_eq!(results["counts"]["gaps"], 1);
    assert_eq!(output.status.code(), Some(1), "{}", lines.join("\n"));
}
