//! `cargo orckales gaps`, through the real binary, on a crate whose oracles
//! are weak on purpose. These tests need `cargo-mutants` and `cargo-llvm-cov`
//! on the path.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process};

/// An authored mutant changes the source of the `authored` fixture in place
/// while it runs, so one test at a time runs on that fixture.
static AUTHORED_FIXTURE: Mutex<()> = Mutex::new(());

fn authored_fixture() -> MutexGuard<'static, ()> {
    AUTHORED_FIXTURE
        .lock()
        .unwrap_or_else(|failed| failed.into_inner())
}

const ENDED_BY_A_READER_THAT_IS_GONE: i32 = 128 + signal_hook::consts::SIGPIPE;

fn fixture(name: &str) -> PathBuf {
    fixture_path(name, "Cargo.toml")
}

fn fixture_path(name: &str, file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .join(file)
}

fn gaps(arguments: &[&str], out: &Path) -> Output {
    gaps_of("weak", arguments, out)
}

fn gaps_of(fixture_name: &str, arguments: &[&str], out: &Path) -> Output {
    command(fixture_name, arguments, out)
        .output()
        .expect("the binary runs")
}

/// The gap check with its output in a pipe, for a test that stops it.
fn start(fixture_name: &str, arguments: &[&str], out: &Path) -> Child {
    command(fixture_name, arguments, out)
        .stdout(Stdio::piped())
        .spawn()
        .expect("the binary runs")
}

fn command(fixture_name: &str, arguments: &[&str], out: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cargo-orckales"));
    command
        .args(["orckales", "gaps", "--manifest-path"])
        .arg(fixture(fixture_name))
        .arg("--out")
        .arg(out)
        .args(arguments)
        // The builds of a run go under its output directory, which is new in
        // each test. sccache leaves this directory out of its keys, so those
        // builds hit its cache.
        .env("SCCACHE_BASEDIRS", out);

    command
}

fn read(file: &Path) -> String {
    std::fs::read_to_string(file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

fn results(out: &Path) -> serde_json::Value {
    serde_json::from_str(&read(&out.join("results.json"))).unwrap()
}

/// Waits until no running process has `marker` in its command line.
#[cfg(target_os = "linux")]
#[track_caller]
fn assert_no_process_with(marker: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let left: Vec<String> = std::fs::read_dir("/proc")
            .unwrap()
            .filter_map(|entry| std::fs::read(entry.ok()?.path().join("cmdline")).ok())
            .map(|arguments| String::from_utf8_lossy(&arguments).replace('\0', " "))
            .filter(|arguments| arguments.contains(marker))
            .collect();
        if left.is_empty() {
            break;
        }

        assert!(Instant::now() < deadline, "still running: {left:?}");
        std::thread::sleep(Duration::from_millis(200));
    }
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

    let output = gaps(&["--timeout", "4", "--deny-gaps"], out.path());
    let lines = lines(&output);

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
    // Nothing restricts this run, so its counts are those of the package.
    assert_eq!(results["partial"], false);
    assert!(!lines.iter().any(|line| line.contains("partial")));

    let killed = mutant(&results, "replace fee -> u64 with 0");
    assert_eq!(killed["class"], "killed");
    assert_eq!(killed["rejections"][0]["property"], "parcel-fee");
    assert_eq!(killed["rejections"][0]["law"], "fee");

    // No history is a heavy parcel, so no history reaches the changed code.
    assert_eq!(
        mutant(&results, "replace + with * in fee")["class"],
        "unreached"
    );
    // Every history reaches the comparison, and no parcel weighs `HEAVY`
    // grams, where `>` and `>=` differ.
    assert_eq!(
        mutant(&results, "replace > with >= in fee")["class"],
        "not-observed"
    );
    assert_eq!(
        mutant(&results, "replace signature -> bool with true")["class"],
        "not-judged"
    );
    let slower = mutant(&results, "replace in_order -> bool with false");
    assert_eq!(slower["class"], "extra-work");
    assert!(
        slower["message"]
            .as_str()
            .unwrap()
            .contains("Declare `work: Some(")
    );
    assert_eq!(
        mutant(&results, "replace /= with *= in width")["class"],
        "crashed"
    );
    assert_eq!(
        mutant(&results, "replace > with >= in width")["class"],
        "timeout"
    );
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

    // `--source` restricts the run, and every place that gives its counts
    // says so.
    assert!(lines[0].ends_with(", partial (--source)"), "{}", lines[0]);
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("orckales: summary ")
                && line.ends_with("0 unowned (partial) (provisional)")),
        "{}",
        lines.join("\n")
    );
    assert_eq!(results(out.path())["partial"], true);
    assert!(read(&out.path().join("summary.md")).contains("- **Partial run.** `--source` "));
}

#[test]
fn an_id_that_is_no_owned_mutant_is_refused() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps(
        &[
            "--property",
            "label-text",
            "--only",
            "m00000000,authored:nothing",
            "--only",
            "x00000000",
        ],
        out.path(),
    );
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(2), "{}", lines.join("\n"));
    assert!(
        lines[0].ends_with(", partial (--only, --property)"),
        "{}",
        lines[0]
    );
    assert_lines(
        &lines,
        &[
            "orckales: refused --only names \"m00000000\", which is no owned mutant of the selected files",
            "orckales: fix name an id that a `gap` line or results.json prints",
        ],
    );
    assert_eq!(lines.last().unwrap(), "orckales: done refused");
}

#[test]
fn a_source_is_the_same_file_however_its_path_is_written() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps(&["--source", "./src/label.rs"], out.path());
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(0), "{}", lines.join("\n"));
    assert_lines(
        &lines,
        &[
            "orckales: blocked src/label.rs#label L",
            "orckales: gap blocked L",
        ],
    );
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

    let output = gaps_of("scoped", &["--timeout", "4", "--deny-gaps"], out.path());
    let lines = lines(&output);
    let read = |file: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(out.path().join(file)).unwrap()).unwrap()
    };
    let results = read("results.json");

    let endless = mutant(&results, "replace is_zero -> bool with false");
    assert_eq!(
        endless["owners"],
        serde_json::json!(["steps-count", "zero-is-zero"])
    );
    assert_eq!(endless["class"], "killed", "{}", lines.join("\n"));
    assert_eq!(endless["rejections"][0]["property"], "zero-is-zero");
    assert!(!has(&lines, "orckales: gap timeout"));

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

#[test]
fn a_survivor_in_code_that_no_history_of_its_owners_reaches_is_unreached() {
    let out = tempfile::tempdir().unwrap();
    let mutants = fixture_path("unreached", "mutants");
    let source = fixture_path("unreached", "src/fare.rs");
    let before = read(&source);

    let output = gaps_of(
        "unreached",
        &["--mutants", mutants.to_str().unwrap(), "--deny-gaps"],
        out.path(),
    );
    let lines = lines(&output);
    let results = results(out.path());

    // Two properties answer for `fare`, and no history of either is a long
    // ride.
    let unreached = mutant(&results, "replace / with * in fare");
    assert_eq!(unreached["class"], "unreached", "{}", lines.join("\n"));
    assert_eq!(
        unreached["owners"],
        serde_json::json!(["medium-fare", "short-fare"])
    );
    let message = unreached["message"].as_str().unwrap();
    assert!(
        message.starts_with("No history of `medium-fare` or `short-fare` reaches this code"),
        "{message}"
    );
    assert!(
        message.contains("Add a history that reaches it"),
        "{message}"
    );

    // The histories of `medium-fare` reach the test for a long ride, so this
    // survivor is not unreached, although no history of `short-fare` reaches
    // it. No history has `LONG` stops, where `>` and `>=` differ.
    assert_eq!(
        mutant(&results, "replace > with >= in fare")["class"],
        "not-observed"
    );

    // Coverage is of the source as it was, after the authored mutants ran:
    // the authored mutant of the long ride is unreached too.
    let authored = mutant(&results, "a long ride costs a whole day pass");
    assert_eq!(authored["id"], "authored:whole-day");
    assert_eq!(authored["class"], "unreached", "{}", lines.join("\n"));
    assert_eq!(read(&source), before);

    assert_lines(
        &lines,
        &[
            "orckales: progress 15/15 not-observed authored:whole-day ",
            "orckales: legend not-observed: ",
            "orckales: legend unreached: No history of the owners reaches the code",
            "orckales: gap not-observed L19 ",
            "orckales: gap unreached L20 m",
            "orckales: gap unreached L20 authored:whole-day ",
        ],
    );
    assert_eq!(results["counts"]["by_class"]["unreached"], 3);
    let summary = read(&out.path().join("summary.md"));
    assert!(summary.contains("- **unreached** `m"), "{summary}");
    assert!(
        summary.contains("| a long ride costs a whole day pass | unreached |"),
        "{summary}"
    );

    // Each owner has a coverage run of its own.
    for owner in ["1", "2"] {
        let report = out.path().join("coverage").join(owner).join("lcov.info");
        assert!(report.is_file(), "no {}", report.display());
    }

    // `unreached` is a gap, and `--deny-gaps` makes it exit code 1.
    assert_eq!(output.status.code(), Some(1), "{}", lines.join("\n"));
}

#[cfg(target_os = "linux")]
#[test]
fn a_reader_that_goes_away_stops_the_run_and_its_child_processes() {
    use std::io::{BufRead, BufReader};

    let out = tempfile::tempdir().unwrap();
    let mut child = start("weak", &[], out.path());

    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    drop(reader);
    assert!(first.starts_with("orckales: config "), "{first}");

    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(ENDED_BY_A_READER_THAT_IS_GONE));

    // The children of the run name its output directory in their arguments.
    assert_no_process_with(&out.path().to_string_lossy());
}

#[test]
fn ownership_follows_calls_and_hidden_or_probe_only_code_is_named() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps_of("calls", &["--deny-gaps"], out.path());
    let lines = lines(&output);
    let results: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.path().join("results.json")).unwrap())
            .unwrap();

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

    assert_lines(
        &lines,
        &[
            "orckales: note unowned src/money.rs#double L",
            "orckales: note 2 mutants of probe-only code are left out",
            "orckales: note 4 mutants of code that the features of this run do not build are left out",
            "orckales: excluded src/cart.rs#tax L16 ",
            "orckales: legend excluded: ",
            "orckales: gap excluded L16 ",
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
    assert!(
        results["mutants"]
            .as_array()
            .unwrap()
            .iter()
            .all(|mutant| mutant["function"] != "cents"),
        "a mutant of code that the features do not build was judged"
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.contains("owns src/money.rs#cents")),
        "{}",
        lines.join("\n")
    );

    assert_eq!(results["counts"]["gaps"], 1);
    assert_eq!(output.status.code(), Some(1), "{}", lines.join("\n"));
}

#[test]
fn a_mutant_in_code_that_the_features_of_the_run_build_is_judged() {
    let out = tempfile::tempdir().unwrap();

    let output = gaps_of(
        "calls",
        &["--features", "cents", "--source", "src/money.rs"],
        out.path(),
    );
    let lines = lines(&output);
    let results = results(out.path());

    assert_eq!(output.status.code(), Some(0), "{}", lines.join("\n"));
    assert!(
        !has(&lines, "orckales: note 4 mutants of code that the features"),
        "{}",
        lines.join("\n")
    );
    let built = mutant(&results, "replace cents -> u64 with 0");
    assert_eq!(built["owners"], serde_json::json!(["cart-total"]));
    assert_eq!(built["class"], "unreached");
}

#[test]
fn authored_mutants_are_applied_in_place_and_judged_as_the_others() {
    let _one_at_a_time = authored_fixture();
    let out = tempfile::tempdir().unwrap();
    let mutants = fixture_path("authored", "mutants");
    let mutants = mutants.to_str().unwrap();
    let sources = ["src/fare.rs", "src/pass.rs"].map(|file| fixture_path("authored", file));
    let before = sources.each_ref().map(|file| read(file));

    let output = gaps_of(
        "authored",
        &["--mutants", mutants, "--timeout", "4"],
        out.path(),
    );
    let lines = lines(&output);
    let results = results(out.path());

    assert_eq!(output.status.code(), Some(0), "{}", lines.join("\n"));
    // The source is as it was, and no journal waits for a restore.
    assert_eq!(sources.each_ref().map(|file| read(file)), before);
    assert!(!out.path().join("journal.json").exists());
    assert_eq!(results["partial"], false);

    // Both owners reject the mutant, each in a run of its own test, and the
    // result holds the verdicts of both.
    let killed = mutant(&results, "a ride costs more than the cap");
    assert_eq!(killed["id"], "authored:forget-the-cap");
    assert_eq!(killed["class"], "killed", "{}", lines.join("\n"));
    assert_eq!(killed["function"], "capped");
    assert_eq!(killed["author"], "the tests of cargo-orckales");
    assert_eq!(
        killed["owners"],
        serde_json::json!(["cap-holds", "fare-of-ride"])
    );
    let rejected_by: Vec<&str> = killed["rejections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rejection| rejection["property"].as_str().unwrap())
        .collect();
    assert!(rejected_by.contains(&"cap-holds"), "{rejected_by:?}");
    assert!(rejected_by.contains(&"fare-of-ride"), "{rejected_by:?}");
    let logs = out.path().join("authored/forget-the-cap");
    let of_cap = read(&logs.join("test-1.log"));
    assert!(of_cap.contains("\"property\":\"cap-holds\""), "{of_cap}");
    assert!(!of_cap.contains("fare-of-ride"), "{of_cap}");
    let of_fare = read(&logs.join("test-2.log"));
    assert!(
        of_fare.contains("\"property\":\"fare-of-ride\""),
        "{of_fare}"
    );
    assert!(!of_fare.contains("cap-holds"), "{of_fare}");

    // No history is a ride of 100 stops. Coverage ran for the owner, and
    // the mutant is not unreached: every history reaches its line, which
    // has no test for a long ride in the source as it was.
    let survivor = mutant(&results, "a ride of 100 stops or more is free");
    assert_eq!(survivor["class"], "not-observed");
    assert_eq!(survivor["owners"], serde_json::json!(["fare-of-ride"]));
    assert!(out.path().join("coverage/1/lcov.info").is_file());
    // The test of the owner does not end, and the time limit ends it.
    let endless = mutant(
        &results,
        "the count of the stops never ends for a ride of no stop",
    );
    assert_eq!(endless["class"], "timeout");
    #[cfg(target_os = "linux")]
    assert_no_process_with(&fixture_path("authored", "target").to_string_lossy());

    // An authored mutant that cannot run is an error of its author: a gap.
    let no_file = mutant(
        &results,
        "a change to a file that the package does not have",
    );
    assert_eq!(no_file["class"], "does-not-apply");
    assert!(
        no_file["message"]
            .as_str()
            .unwrap()
            .contains("`src/tickets.rs` cannot be read")
    );
    let twice = mutant(&results, "a text that the source holds more than once");
    assert_eq!(twice["class"], "does-not-apply");
    assert_eq!(
        twice["message"],
        "Update the `find` text of this authored mutant so that it occurs exactly once in the source. It occurs more than once in `src/fare.rs`."
    );
    let no_build = mutant(&results, "code that does not build");
    assert_eq!(no_build["class"], "does-not-apply");
    assert_eq!(
        no_build["owners"],
        serde_json::json!(["cap-holds", "fare-of-ride"])
    );
    assert!(
        no_build["message"]
            .as_str()
            .unwrap()
            .starts_with("Correct the `replace` text of this authored mutant")
    );
    assert!(read(&out.path().join("authored/no-build/build.log")).contains("error[E0599]"));
    assert_eq!(results["counts"]["unviable"], 0);

    // Its only owner fails with no mutant active.
    let blocked = mutant(&results, "a day of a pass costs two rides");
    assert_eq!(blocked["class"], "blocked");
    assert_eq!(blocked["owners"], serde_json::json!(["pass-price"]));
    // No property owns `free`.
    let unowned = results["unowned"]
        .as_array()
        .unwrap()
        .iter()
        .find(|mutant| mutant["id"] == "authored:free-single-stop")
        .expect("the mutant is unowned");
    assert_eq!(unowned["function"], "free");
    assert_eq!(unowned["author"], "the tests of cargo-orckales");

    assert_lines(
        &lines,
        &[
            "orckales: note unowned src/fare.rs#free L24 a ride of one stop is free",
            "orckales: blocked src/pass.rs#pass L5 authored:pass-for-two a day of a pass costs two rides",
            "orckales: legend does-not-apply: ",
            "orckales: gap does-not-apply L0 authored:no-such-file ",
            "orckales: gap does-not-apply L18 authored:no-build ",
            "orckales: gap not-observed L13 authored:free-long-rides ",
        ],
    );
    // The mutants of cargo-mutants and the authored mutants count in one
    // total: the six authored mutants come after the others.
    let progress: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("orckales: progress "))
        .collect();
    let total = progress.len();
    assert!(total > 6, "{progress:?}");
    for (index, line) in progress.iter().enumerate() {
        let count = format!("orckales: progress {}/{total} ", index + 1);
        assert!(line.starts_with(&count), "{line}");
        assert_eq!(index >= total - 6, line.contains(" authored:"), "{line}");
    }

    let summary = read(&out.path().join("summary.md"));
    assert!(summary.contains("## Authored mutants"), "{summary}");
    assert!(summary.contains(
        "| `authored:forget-the-cap` | the tests of cargo-orckales | `src/fare.rs#capped` line 18 | a ride costs more than the cap | killed |"
    ));
    assert!(!summary.contains("Partial run"));

    // A second run names one mutant of each kind, and only they run again.
    let of_cargo_mutants = mutant(&results, "replace capped -> u64 with 0")["id"]
        .as_str()
        .unwrap();
    let only = format!("{of_cargo_mutants},authored:free-long-rides");

    let output = gaps_of(
        "authored",
        &["--mutants", mutants, "--timeout", "4", "--only", &only],
        out.path(),
    );
    let lines = self::lines(&output);
    let results = self::results(out.path());

    assert_eq!(output.status.code(), Some(0), "{}", lines.join("\n"));
    let classes: Vec<(&str, &str)> = results["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|mutant| {
            (
                mutant["id"].as_str().unwrap(),
                mutant["class"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        classes,
        [
            ("authored:free-long-rides", "not-observed"),
            (of_cargo_mutants, "killed")
        ]
    );
    assert_lines(
        &lines,
        &[
            "orckales: progress 1/2 killed ",
            "orckales: progress 2/2 not-observed authored:free-long-rides ",
            "orckales: summary 2 mutants in owned code: 1 killed, 1 gaps, 0 unviable; 0 unowned (partial) (provisional)",
        ],
    );
    // The run is about the two mutants, so it has no word on other code.
    assert!(lines[0].ends_with(", partial (--only)"), "{}", lines[0]);
    assert!(!has(&lines, "orckales: note "));
    assert!(!has(&lines, "orckales: blocked "));
    assert_eq!(results["partial"], true);
    assert_eq!(results["unowned"], serde_json::json!([]));
    assert!(read(&out.path().join("summary.md")).contains("- **Partial run.** `--only` "));
    assert_eq!(sources.each_ref().map(|file| read(file)), before);
}

#[test]
fn a_source_selects_the_authored_mutants_of_its_file() {
    let _one_at_a_time = authored_fixture();
    let out = tempfile::tempdir().unwrap();
    let mutants = fixture_path("authored", "mutants");

    let output = gaps_of(
        "authored",
        &[
            "--mutants",
            mutants.to_str().unwrap(),
            "--source",
            "src/pass.rs",
        ],
        out.path(),
    );
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(0), "{}", lines.join("\n"));
    let authored: Vec<&String> = lines
        .iter()
        .filter(|line| line.contains(" authored:"))
        .collect();
    assert_eq!(
        authored,
        [
            "orckales: blocked src/pass.rs#pass L5 authored:pass-for-two a day of a pass costs two rides",
            "orckales: gap blocked L5 authored:pass-for-two a day of a pass costs two rides",
        ]
    );
}

#[test]
fn a_run_stopped_in_the_middle_of_an_authored_mutant_leaves_the_source_as_it_was() {
    let _one_at_a_time = authored_fixture();
    let out = tempfile::tempdir().unwrap();
    let mutants = fixture_path("authored", "mutants");
    let source = fixture_path("authored", "src/fare.rs");
    let before = read(&source);

    // The test of the owner does not end under this mutant, so the mutant
    // stays in the file until the run stops.
    let mut child = start(
        "authored",
        &[
            "--mutants",
            mutants.to_str().unwrap(),
            "--only",
            "authored:stuck-count",
            "--timeout",
            "600",
        ],
        out.path(),
    );
    let deadline = Instant::now() + Duration::from_secs(300);
    while std::fs::read_to_string(&source).is_ok_and(|now| now == before) {
        assert!(Instant::now() < deadline, "the mutant was not applied");
        assert_eq!(child.try_wait().unwrap(), None, "the run ended early");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(out.path().join("journal.json").exists());

    kill_process(Pid::from_child(&child), Signal::TERM).unwrap();
    let output = child.wait_with_output().unwrap();
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(143), "{}", lines.join("\n"));
    assert_eq!(lines.last().unwrap(), "orckales: done stopped (SIGTERM)");
    assert_eq!(read(&source), before);
    assert!(!out.path().join("journal.json").exists());
    #[cfg(target_os = "linux")]
    assert_no_process_with(&fixture_path("authored", "target").to_string_lossy());
}

#[test]
fn a_journal_that_a_killed_run_left_is_restored_first() {
    let out = tempfile::tempdir().unwrap();
    let source = out.path().join("fare.rs");
    let journal = out.path().join("journal.json");
    let no_mutants = out.path().join("no-mutants");
    std::fs::write(&source, "the mutant\n").unwrap();
    std::fs::write(
        &journal,
        serde_json::json!({ "file": source, "content": "as it was\n" }).to_string(),
    )
    .unwrap();
    std::fs::create_dir(&no_mutants).unwrap();

    // The run restores the file, then it is refused for its empty directory.
    let output = gaps(&["--mutants", no_mutants.to_str().unwrap()], out.path());
    let lines = lines(&output);

    assert_eq!(output.status.code(), Some(2), "{}", lines.join("\n"));
    assert!(lines[0].starts_with("orckales: config "), "{}", lines[0]);
    assert_eq!(
        lines[1],
        format!(
            "orckales: note restored {} from the journal of a run that did not end: an authored mutant was in it",
            source.display()
        )
    );
    assert!(
        lines[2].starts_with("orckales: refused --mutants names "),
        "{}",
        lines[2]
    );
    assert!(lines[2].ends_with(", which holds no `*.json` file"));
    assert_eq!(read(&source), "as it was\n");
    assert!(!journal.exists());
}

#[test]
fn a_file_that_is_not_an_authored_mutant_is_refused_before_the_baseline() {
    let mutant = |change: &dyn Fn(&mut serde_json::Value)| {
        let mut mutant = serde_json::json!({
            "id": "wrong-word",
            "source": "src/label.rs",
            "find": "parcel-",
            "replace": "package-",
            "intent": "the label has another word",
            "author": "the tests",
        });
        change(&mut mutant);

        mutant.to_string()
    };
    let valid = mutant(&|_| {});
    let with = |field: &'static str, value: serde_json::Value| {
        mutant(&move |mutant| mutant[field] = value.clone())
    };
    let not_one = "orckales: refused one.json is not an authored mutant: ";
    let cases: Vec<(Vec<String>, String)> = vec![
        (vec!["{".to_string()], format!("{not_one}it is not JSON: ")),
        (
            vec![format!("[{valid}]")],
            format!("{not_one}it is not a JSON object"),
        ),
        (
            vec![with("line", 3.into())],
            format!("{not_one}unknown field `line`"),
        ),
        (
            vec![mutant(&|mutant| {
                mutant.as_object_mut().unwrap().remove("author");
            })],
            format!("{not_one}missing field `author`"),
        ),
        (
            vec![with("find", 3.into())],
            format!("{not_one}invalid type: integer `3`, expected a string"),
        ),
        (
            vec![with("intent", "".into())],
            format!("{not_one}the field `intent` is empty"),
        ),
        (
            vec![with("intent", "two\nlines".into())],
            format!("{not_one}the field `intent` has a line break"),
        ),
        (
            vec![with("id", "wrong word".into())],
            "orckales: refused one.json: the id \"wrong word\" has a character other than a letter, a digit, `-`, and `_`".to_string(),
        ),
        (
            vec![valid.clone(), valid.clone()],
            "orckales: refused one.json and two.json both have the id \"wrong-word\"".to_string(),
        ),
        (
            vec![with("replace", "parcel-".into())],
            "orckales: refused one.json: `find` and `replace` are the same text".to_string(),
        ),
        (
            vec![with("source", "../weak/src/label.rs".into())],
            "orckales: refused one.json: `source` is ../weak/src/label.rs, which leaves package orckales-weak".to_string(),
        ),
        (
            vec![with("source", "/etc/hosts".into())],
            "orckales: refused one.json: `source` is /etc/hosts, which leaves package orckales-weak".to_string(),
        ),
    ];

    for (files, refused) in cases {
        let out = tempfile::tempdir().unwrap();
        let mutants = tempfile::tempdir().unwrap();
        for (name, content) in ["one.json", "two.json"].iter().zip(&files) {
            std::fs::write(mutants.path().join(name), content).unwrap();
        }

        let output = gaps(&["--mutants", mutants.path().to_str().unwrap()], out.path());
        let lines = lines(&output);

        assert_eq!(output.status.code(), Some(2), "{}", lines.join("\n"));
        assert_lines(&lines, &[&refused, "orckales: fix "]);
        assert_eq!(lines.last().unwrap(), "orckales: done refused");
        assert!(!has(&lines, "orckales: baseline "), "{}", lines.join("\n"));
    }
}

#[test]
fn a_second_run_on_the_same_output_directory_is_refused() {
    use std::io::{BufRead, BufReader};

    let out = tempfile::tempdir().unwrap();
    let mut first = start("weak", &[], out.path());

    // The first run has the lock when it says its first line.
    let mut reader = BufReader::new(first.stdout.take().unwrap());
    let mut config = String::new();
    reader.read_line(&mut config).unwrap();
    assert!(config.starts_with("orckales: config "), "{config}");

    let second = gaps(&[], out.path());
    assert_eq!(second.status.code(), Some(2));
    assert_eq!(
        lines(&second),
        [
            format!(
                "orckales: refused another gap check runs with the output directory {}",
                out.path().display()
            ),
            "orckales: fix wait for that run to end, or give this run a directory of its own with --out".to_string(),
            "orckales: done refused".to_string(),
        ]
    );

    // The first run never gives the lock back: the kernel does, when the
    // process ends. The file of the lock stays, and it is no lock: a third
    // run gets as far as its own mistake, a directory that does not exist.
    kill_process(Pid::from_child(&first), Signal::TERM).unwrap();
    assert_eq!(first.wait().unwrap().code(), Some(143));
    assert!(out.path().join("lock").exists());

    let nothing = out.path().join("nothing");
    let third = gaps(&["--mutants", nothing.to_str().unwrap()], out.path());
    assert_eq!(third.status.code(), Some(2));
    assert_lines(&lines(&third), &["orckales: refused --mutants names "]);
}

#[test]
fn a_mutants_toml_of_the_package_takes_no_mutant_out_of_the_check() {
    let out = tempfile::tempdir().unwrap();
    let config = fixture("calls").with_file_name(".cargo/mutants.toml");
    assert_eq!(
        std::fs::read_to_string(config).unwrap().trim(),
        r#"exclude_globs = ["src/money.rs"]"#
    );

    let output = gaps_of("calls", &["--source", "src/money.rs"], out.path());
    let lines = lines(&output);
    let results: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.path().join("results.json")).unwrap())
            .unwrap();

    assert_eq!(output.status.code(), Some(0), "{}", lines.join("\n"));
    assert_eq!(
        mutant(&results, "replace round -> u64 with 0")["class"],
        "killed"
    );
}
