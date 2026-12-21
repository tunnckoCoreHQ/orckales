use std::fmt::{self, Display, Formatter};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use super::classify::{Class, Judged};
use super::process::Interrupt;
use super::report::Counts;
use super::subjects::Subject;

pub const EXIT_GAPS: u8 = 1;
pub const EXIT_REFUSED: u8 = 2;
pub const EXIT_ERROR: u8 = 3;

static READER_GONE: AtomicBool = AtomicBool::new(false);

pub enum Line<'a> {
    Config {
        package: &'a str,
        seed: u64,
        out: &'a Path,
        restrictions: &'a [&'static str],
    },
    Baseline(BaselineResult<'a>),
    Note(Note<'a>),
    Excluded(&'a Subject),
    Blocked(&'a Subject),
    Progress {
        done: usize,
        total: usize,
        judged: &'a Judged,
    },
    Busy {
        done: usize,
        total: usize,
        seconds: u64,
        owner: &'a str,
    },
    Summary {
        counts: &'a Counts,
        partial: bool,
        provisional: bool,
    },
    Legend(Class),
    Function(&'a Subject),
    Gap(&'a Judged),
    Refused(&'a str),
    Fix(&'a str),
    Error(&'a str),
    Done(Done<'a>),
}

pub enum BaselineResult<'a> {
    Pass {
        file: &'a str,
        properties: usize,
        units: usize,
    },
    Fail {
        file: &'a str,
        failing: usize,
        properties: usize,
    },
    All {
        failed: usize,
        files: usize,
    },
}

pub enum Note<'a> {
    Unowned(&'a Subject),
    ProbeOnly {
        mutants: usize,
    },
    NotBuilt {
        mutants: usize,
    },
    Unread {
        file: &'a str,
        reason: &'a str,
    },
    PathWithoutMutant {
        property: &'a str,
        file: &'a str,
        path: &'a str,
    },
    RestoredFromTheJournal {
        file: &'a Path,
    },
    NoCoverageTool,
    CoverageRunFailed {
        owner: &'a str,
        log: &'a Path,
    },
}

pub enum Done<'a> {
    Completed { gaps: usize, report: &'a Path },
    Refused,
    Error { log: Option<&'a Path> },
    Stopped(Interrupt),
}

pub enum Under<'a> {
    Failing { property: &'a str, unit: &'a str },
    NoUnitRan { property: &'a str },
    Law(&'a str),
    Failure(&'a str),
    Difference(&'a str),
    Counterexample(&'a str),
    Replay(&'a str),
}

macro_rules! kinds {
    ($($variant:ident => $kind:literal,)*) => {
        impl Line<'_> {
            #[cfg(test)]
            const KINDS: &'static [&'static str] = &[$($kind),*];

            fn kind(&self) -> &'static str {
                match self {
                    $(Line::$variant { .. } => $kind,)*
                }
            }
        }
    };
}

kinds! {
    Config => "config",
    Baseline => "baseline",
    Note => "note",
    Excluded => "excluded",
    Blocked => "blocked",
    Progress => "progress",
    Busy => "busy",
    Summary => "summary",
    Legend => "legend",
    Function => "function",
    Gap => "gap",
    Refused => "refused",
    Fix => "fix",
    Error => "error",
    Done => "done",
}

impl Display for Line<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "orckales: {} ", self.kind())?;

        match self {
            Line::Config {
                package,
                seed,
                out,
                restrictions,
            } => {
                write!(f, "package {package}, seed {seed}, out {}", out.display())?;
                if !restrictions.is_empty() {
                    write!(f, ", partial ({})", restrictions.join(", "))?;
                }

                Ok(())
            }
            Line::Baseline(BaselineResult::Pass {
                file,
                properties,
                units,
            }) => write!(f, "pass {file}: {properties} properties, {units} units"),
            Line::Baseline(BaselineResult::Fail {
                file,
                failing,
                properties,
            }) => write!(f, "fail {file}: {failing} of {properties} properties fail"),
            Line::Baseline(BaselineResult::All { failed: 0, files }) => {
                write!(f, "all {files} oracle files pass")
            }
            Line::Baseline(BaselineResult::All { failed, files }) => {
                write!(f, "{failed} of {files} oracle files failed (provisional)")
            }
            Line::Note(Note::Unowned(mutant)) => write!(
                f,
                "unowned {} L{} {}",
                mutant.place(),
                mutant.line,
                mutant.change
            ),
            Line::Note(Note::ProbeOnly { mutants }) => write!(
                f,
                "{mutants} mutants of probe-only code are left out: the arguments of `probe`, `work::add`, and `work::tick` report to the oracle and change no behavior"
            ),
            Line::Note(Note::NotBuilt { mutants }) => write!(
                f,
                "{mutants} mutants of code that the features of this run do not build are left out: a `cfg` attribute takes that code out of this build, so check it in a run with features that build it"
            ),
            Line::Note(Note::Unread { file, reason }) => write!(
                f,
                "cannot read {file} as Rust source, so no call from it is followed: {reason}"
            ),
            Line::Note(Note::PathWithoutMutant {
                property,
                file,
                path,
            }) => write!(
                f,
                "property \"{property}\" owns {file}#{path}, and no mutant is in a function of that path"
            ),
            Line::Note(Note::RestoredFromTheJournal { file }) => write!(
                f,
                "restored {} from the journal of a run that did not end: an authored mutant was in it",
                file.display()
            ),
            Line::Note(Note::NoCoverageTool) => f.write_str(
                "cargo-llvm-cov is not installed, so the check cannot tell which not-observed mutants no history reaches; run `cargo install --locked cargo-llvm-cov`",
            ),
            Line::Note(Note::CoverageRunFailed { owner, log }) => write!(
                f,
                "the coverage run of `{owner}` failed, so the check cannot tell which not-observed mutants no history reaches; its log is {}",
                log.display()
            ),
            Line::Excluded(mutant) => write!(
                f,
                "{} L{} {} mutants::skip",
                mutant.place(),
                mutant.line,
                mutant.id
            ),
            Line::Blocked(mutant) => write!(
                f,
                "{} L{} {} {}",
                mutant.place(),
                mutant.line,
                mutant.id,
                mutant.change
            ),
            Line::Progress {
                done,
                total,
                judged,
            } => write!(
                f,
                "{done}/{total} {} {} {}",
                judged.class.name(),
                judged.subject.id,
                judged.subject.change
            ),
            Line::Busy {
                done,
                total,
                seconds,
                owner,
            } => write!(
                f,
                "{done}/{total} mutants after {seconds}s, with the test of `{owner}`"
            ),
            Line::Summary {
                counts,
                partial,
                provisional,
            } => {
                write!(
                    f,
                    "{} mutants in owned code: {} killed, {} gaps, {} unviable; {} unowned",
                    counts.mutants, counts.killed, counts.gaps, counts.unviable, counts.unowned
                )?;
                if *partial {
                    f.write_str(" (partial)")?;
                }
                if *provisional {
                    f.write_str(" (provisional)")?;
                }

                Ok(())
            }
            Line::Legend(class) => write!(f, "{}: {}", class.name(), legend(*class)),
            Line::Function(subject) => f.write_str(&subject.place()),
            Line::Gap(gap) => write!(
                f,
                "{} L{} {} {}",
                gap.class.name(),
                gap.subject.line,
                gap.subject.id,
                gap.subject.change
            ),
            Line::Refused(cause) => f.write_str(cause),
            Line::Fix(correction) => f.write_str(correction),
            Line::Error(message) => f.write_str(message),
            Line::Done(Done::Completed { gaps, report }) => {
                write!(f, "completed, {gaps} gaps, report {}", report.display())
            }
            Line::Done(Done::Refused) => f.write_str("refused"),
            Line::Done(Done::Error { log: Some(log) }) => {
                write!(f, "error, log {}", log.display())
            }
            Line::Done(Done::Error { log: None }) => f.write_str("error, log not written"),
            Line::Done(Done::Stopped(interrupt)) => write!(f, "stopped ({})", interrupt.name()),
        }
    }
}

impl Display for Under<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("  ")?;

        match self {
            Under::Failing { property, unit } => write!(f, "failing: {property} | {unit}"),
            Under::NoUnitRan { property } => {
                write!(f, "failing: {property} | no unit ran; its test ended early")
            }
            Under::Law(law) => write!(f, "law: {law}"),
            Under::Failure(kind) => write!(f, "failure: {kind}"),
            Under::Difference(detail) => write!(f, "difference: {detail}"),
            Under::Counterexample(history) => write!(f, "counterexample: {history}"),
            Under::Replay(command) => write!(f, "replay: {command}"),
        }
    }
}

fn legend(class: Class) -> &'static str {
    match class {
        Class::NotObserved => {
            "No observation changed, and no unit did more work. Observe the value the code changes in the driver of its owner, and let a law compare it; or add a constructed history on which the changed code gives a different result."
        }
        Class::Unreached => {
            "No history of the owners reaches the code: the line of the mutant has no hit in the coverage of the owner tests. Add a history that reaches it: add the missing dimension to the history grammar, or add a constructed history."
        }
        Class::NotJudged => {
            "An observation changed, and every check accepted it. Make a law of the owner reject the changed observation."
        }
        Class::ExtraWork => {
            "No observation changed, and a unit did more work: the mutant lost a shortcut. Declare `work: Some(<ratio>)` on the owner, so that its work bound rejects the mutant."
        }
        Class::RandomOnlyKill => {
            "A law rejected the mutant only in the random campaign, which another seed does not repeat. Keep the counterexample as a fixed history."
        }
        Class::Crashed => {
            "Production panicked, or the test process ended, where no law judged it: a gap, not a kill. Record the panic as an observation with `caught`, and state the law that decides the outcome."
        }
        Class::FrameworkError => {
            "Only a framework check failed, such as reach, and it judges no behavior. State the law that decides the outcome, and let it reject the change."
        }
        Class::Timeout => {
            "The owner tests did not end in time. Bound their run, and let a law reject a run that does not end."
        }
        Class::Blocked => {
            "Every owner fails with no mutant active, so nothing judged the mutant. Make the owner pass, then check again."
        }
        Class::Excluded => {
            "A `mutants::skip` attribute hides owned code from cargo-mutants, so no mutant of it was judged. Remove the attribute."
        }
        Class::DoesNotApply => {
            "An authored mutant has no place in its source, or the package does not build with it, so nothing judged it. Correct the file of the mutant."
        }
        Class::Killed | Class::Unviable => "Not a gap.",
    }
}

pub trait Output {
    fn say(&self, line: Line<'_>);

    fn under(&self, line: Under<'_>);
}

pub struct StandardOutput;

impl Output for StandardOutput {
    fn say(&self, line: Line<'_>) {
        print(line);
    }

    fn under(&self, line: Under<'_>) {
        print(line);
    }
}

fn print(line: impl Display) {
    if writeln!(std::io::stdout(), "{line}").is_err() {
        READER_GONE.store(true, Ordering::SeqCst);
    }
}

pub fn reader_gone() -> bool {
    READER_GONE.load(Ordering::SeqCst)
}

#[cfg(test)]
#[derive(Default)]
pub struct Collector {
    lines: std::cell::RefCell<Vec<String>>,
}

#[cfg(test)]
impl Collector {
    pub fn lines(&self) -> Vec<String> {
        self.lines.borrow().clone()
    }
}

#[cfg(test)]
impl Output for Collector {
    fn say(&self, line: Line<'_>) {
        self.lines.borrow_mut().push(line.to_string());
    }

    fn under(&self, line: Under<'_>) {
        self.lines.borrow_mut().push(line.to_string());
    }
}

pub enum Stop {
    Refused { cause: String, fix: String },
    Failed { message: String, log: String },
    Interrupted(Interrupt),
}

impl Stop {
    pub fn refused(cause: impl Into<String>, fix: impl Into<String>) -> Self {
        Stop::Refused {
            cause: cause.into(),
            fix: fix.into(),
        }
    }

    pub fn failed(message: impl Into<String>, log: impl Into<String>) -> Self {
        Stop::Failed {
            message: message.into(),
            log: log.into(),
        }
    }
}

pub fn exit(code: u8) -> ExitCode {
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;

    fn kinds_of_the_table() -> BTreeSet<&'static str> {
        let gaps = crate::docs::find("gaps")
            .expect("the gap check has a reference document")
            .content;
        let (_, lines_and_later) = gaps
            .split_once("\n## Output lines\n")
            .expect("the document has the table of output lines");

        lines_and_later
            .lines()
            .skip_while(|line| !line.starts_with('|'))
            .take_while(|line| line.starts_with('|'))
            .skip(2)
            .flat_map(|row| {
                let kinds = row.split('|').nth(1).expect("a row has a cell of kinds");

                kinds.split('`').skip(1).step_by(2)
            })
            .collect()
    }

    fn mutant() -> Subject {
        Subject {
            id: "m0a1b2c3d".to_string(),
            name: "src/parcel.rs:5:5: replace * with + in fee".to_string(),
            file: "src/parcel.rs".to_string(),
            line: 5,
            function: Some("fee".to_string()),
            change: "replace * with + in fee".to_string(),
            owners: vec!["parcel-fee".to_string()],
            author: None,
        }
    }

    fn judged(class: Class) -> Judged {
        Judged {
            subject: mutant(),
            class,
            rejections: Vec::new(),
            message: None,
        }
    }

    #[test]
    fn the_table_of_output_lines_has_each_kind_of_line_and_no_other() {
        let of_the_code: BTreeSet<&str> = Line::KINDS.iter().copied().collect();

        assert_eq!(kinds_of_the_table(), of_the_code);
    }

    #[test]
    fn each_form_of_a_line_has_its_text() {
        let mutant = mutant();
        let gap = judged(Class::NotObserved);
        let counts = Counts {
            mutants: 8,
            killed: 5,
            gaps: 2,
            unviable: 1,
            unowned: 4,
            by_class: BTreeMap::new(),
        };
        let output = Collector::default();

        output.say(Line::Config {
            package: "parcel",
            seed: 7,
            out: Path::new("/out/parcel"),
            restrictions: &[],
        });
        output.say(Line::Config {
            package: "parcel",
            seed: 7,
            out: Path::new("/out/parcel"),
            restrictions: &["--only", "--source"],
        });
        output.say(Line::Baseline(BaselineResult::Pass {
            file: "tests/fee_oracle.rs",
            properties: 2,
            units: 9,
        }));
        output.say(Line::Baseline(BaselineResult::Fail {
            file: "tests/label_oracle.rs",
            failing: 1,
            properties: 3,
        }));
        output.say(Line::Baseline(BaselineResult::All {
            failed: 0,
            files: 2,
        }));
        output.say(Line::Baseline(BaselineResult::All {
            failed: 1,
            files: 2,
        }));
        output.say(Line::Note(Note::Unowned(&mutant)));
        output.say(Line::Note(Note::ProbeOnly { mutants: 2 }));
        output.say(Line::Note(Note::NotBuilt { mutants: 4 }));
        output.say(Line::Note(Note::Unread {
            file: "src/broken.rs",
            reason: "expected `;`",
        }));
        output.say(Line::Note(Note::PathWithoutMutant {
            property: "parcel-fee",
            file: "src/parcel.rs",
            path: "Parcel::fee",
        }));
        output.say(Line::Note(Note::RestoredFromTheJournal {
            file: Path::new("/work/parcel/src/parcel.rs"),
        }));
        output.say(Line::Note(Note::NoCoverageTool));
        output.say(Line::Note(Note::CoverageRunFailed {
            owner: "parcel-fee",
            log: Path::new("/out/parcel/coverage/1/cargo-llvm-cov.log"),
        }));
        output.say(Line::Excluded(&mutant));
        output.say(Line::Blocked(&mutant));
        output.say(Line::Progress {
            done: 3,
            total: 8,
            judged: &gap,
        });
        output.say(Line::Busy {
            done: 3,
            total: 8,
            seconds: 61,
            owner: "parcel-fee",
        });
        output.say(Line::Summary {
            counts: &counts,
            partial: false,
            provisional: false,
        });
        output.say(Line::Summary {
            counts: &counts,
            partial: true,
            provisional: false,
        });
        output.say(Line::Summary {
            counts: &counts,
            partial: false,
            provisional: true,
        });
        output.say(Line::Summary {
            counts: &counts,
            partial: true,
            provisional: true,
        });
        output.say(Line::Legend(Class::Timeout));
        output.say(Line::Function(&mutant));
        output.say(Line::Gap(&gap));
        output.say(Line::Refused("the workspace has no package named nothing"));
        output.say(Line::Fix("name one of: parcel"));
        output.say(Line::Error("cargo-mutants cannot list the mutants"));
        output.say(Line::Done(Done::Completed {
            gaps: 2,
            report: Path::new("/out/parcel/summary.md"),
        }));
        output.say(Line::Done(Done::Refused));
        output.say(Line::Done(Done::Error {
            log: Some(Path::new("/out/parcel/error.log")),
        }));
        output.say(Line::Done(Done::Error { log: None }));
        output.say(Line::Done(Done::Stopped(Interrupt::Term)));

        assert_eq!(
            output.lines(),
            [
                "orckales: config package parcel, seed 7, out /out/parcel",
                "orckales: config package parcel, seed 7, out /out/parcel, partial (--only, --source)",
                "orckales: baseline pass tests/fee_oracle.rs: 2 properties, 9 units",
                "orckales: baseline fail tests/label_oracle.rs: 1 of 3 properties fail",
                "orckales: baseline all 2 oracle files pass",
                "orckales: baseline 1 of 2 oracle files failed (provisional)",
                "orckales: note unowned src/parcel.rs#fee L5 replace * with + in fee",
                "orckales: note 2 mutants of probe-only code are left out: the arguments of `probe`, `work::add`, and `work::tick` report to the oracle and change no behavior",
                "orckales: note 4 mutants of code that the features of this run do not build are left out: a `cfg` attribute takes that code out of this build, so check it in a run with features that build it",
                "orckales: note cannot read src/broken.rs as Rust source, so no call from it is followed: expected `;`",
                "orckales: note property \"parcel-fee\" owns src/parcel.rs#Parcel::fee, and no mutant is in a function of that path",
                "orckales: note restored /work/parcel/src/parcel.rs from the journal of a run that did not end: an authored mutant was in it",
                "orckales: note cargo-llvm-cov is not installed, so the check cannot tell which not-observed mutants no history reaches; run `cargo install --locked cargo-llvm-cov`",
                "orckales: note the coverage run of `parcel-fee` failed, so the check cannot tell which not-observed mutants no history reaches; its log is /out/parcel/coverage/1/cargo-llvm-cov.log",
                "orckales: excluded src/parcel.rs#fee L5 m0a1b2c3d mutants::skip",
                "orckales: blocked src/parcel.rs#fee L5 m0a1b2c3d replace * with + in fee",
                "orckales: progress 3/8 not-observed m0a1b2c3d replace * with + in fee",
                "orckales: busy 3/8 mutants after 61s, with the test of `parcel-fee`",
                "orckales: summary 8 mutants in owned code: 5 killed, 2 gaps, 1 unviable; 4 unowned",
                "orckales: summary 8 mutants in owned code: 5 killed, 2 gaps, 1 unviable; 4 unowned (partial)",
                "orckales: summary 8 mutants in owned code: 5 killed, 2 gaps, 1 unviable; 4 unowned (provisional)",
                "orckales: summary 8 mutants in owned code: 5 killed, 2 gaps, 1 unviable; 4 unowned (partial) (provisional)",
                "orckales: legend timeout: The owner tests did not end in time. Bound their run, and let a law reject a run that does not end.",
                "orckales: function src/parcel.rs#fee",
                "orckales: gap not-observed L5 m0a1b2c3d replace * with + in fee",
                "orckales: refused the workspace has no package named nothing",
                "orckales: fix name one of: parcel",
                "orckales: error cargo-mutants cannot list the mutants",
                "orckales: done completed, 2 gaps, report /out/parcel/summary.md",
                "orckales: done refused",
                "orckales: done error, log /out/parcel/error.log",
                "orckales: done error, log not written",
                "orckales: done stopped (SIGTERM)",
            ]
        );
    }

    #[test]
    fn each_line_of_a_failing_unit_is_indented_under_its_label() {
        let output = Collector::default();

        output.under(Under::Failing {
            property: "label-text",
            unit: "fixed seed 1",
        });
        output.under(Under::NoUnitRan {
            property: "label-text",
        });
        output.under(Under::Law("label text"));
        output.under(Under::Failure("a driver crash"));
        output.under(Under::Difference("left 1, right 2"));
        output.under(Under::Counterexample("0"));
        output.under(Under::Replay("cargo test -p parcel -- --exact label_text"));

        assert_eq!(
            output.lines(),
            [
                "  failing: label-text | fixed seed 1",
                "  failing: label-text | no unit ran; its test ended early",
                "  law: label text",
                "  failure: a driver crash",
                "  difference: left 1, right 2",
                "  counterexample: 0",
                "  replay: cargo test -p parcel -- --exact label_text",
            ]
        );
    }
}
