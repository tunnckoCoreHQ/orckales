//! Lints for oracle files: the Rust files in which a line starts with a call
//! of `oracle_property!`.
//!
//! Every lint is forbidden, so an `#[allow]` in the code cannot silence it.
//! The lints read the source before macros expand, so they see what the
//! author wrote.

#![feature(rustc_private)]

extern crate rustc_ast;
extern crate rustc_errors;
extern crate rustc_lint;
extern crate rustc_session;
extern crate rustc_span;

use std::collections::HashMap;

use rustc_ast::visit::{self, Visitor};
use rustc_ast::{
    AssocItemKind, AttrKind, Attribute, Expr, ExprKind, Item, ItemKind, MacCall, Path,
};
use rustc_errors::DiagDecorator;
use rustc_lint::{EarlyContext, EarlyLintPass, LintContext, LintStore};
use rustc_session::{Session, declare_lint, impl_lint_pass};
use rustc_span::{BytePos, Span};

dylint_linting::dylint_library!();

declare_lint! {
    /// A plain test in an oracle file. An oracle file holds properties only,
    /// so every test in it has a law record, a calibration, and reach.
    pub ORCKALES_UNIT_TEST,
    Forbid,
    "a plain test in an oracle file"
}

declare_lint! {
    /// `#[ignore]` or `#[should_panic]` in an oracle file. A property that
    /// does not run, or that passes when it panics, judges nothing.
    pub ORCKALES_DISABLED,
    Forbid,
    "a disabled or inverted test in an oracle file"
}

declare_lint! {
    /// `proptest!`, `prop_state_machine!`, or a hand-made `TestRunner` in an
    /// oracle file. Generated tests go through `oracle_property!`.
    pub ORCKALES_RAW_PROPTEST,
    Forbid,
    "a generated test outside `oracle_property!` in an oracle file"
}

declare_lint! {
    /// A clock, randomness, a sleep, or the environment in the `model`, the
    /// `check`, or `reached` of an oracle. The same history must give the
    /// same judgment on every run.
    pub ORCKALES_IMPURE_MODEL,
    Forbid,
    "a model or a check that reads a clock, randomness, or the environment"
}

/// The pass, with what it has learned about each source file so far.
#[derive(Default)]
struct OracleFiles {
    /// Whether the file that starts at a position declares a property.
    declares_property: HashMap<BytePos, bool>,
}

impl_lint_pass!(OracleFiles => [
    ORCKALES_UNIT_TEST,
    ORCKALES_DISABLED,
    ORCKALES_RAW_PROPTEST,
    ORCKALES_IMPURE_MODEL,
]);

#[unsafe(no_mangle)]
pub fn register_lints(_session: &Session, lint_store: &mut LintStore) {
    lint_store.register_lints(&[
        ORCKALES_UNIT_TEST,
        ORCKALES_DISABLED,
        ORCKALES_RAW_PROPTEST,
        ORCKALES_IMPURE_MODEL,
    ]);
    lint_store.register_pre_expansion_lint_pass(Box::new(|| Box::new(OracleFiles::default())));
}

/// What a line that declares a property starts with.
const PROPERTY_MACROS: [&str; 2] = ["oracle_property!", "orckales_core::oracle_property!"];
const TEST_ATTRIBUTES: [&str; 3] = ["test", "rstest", "test_case"];
const DISABLING_ATTRIBUTES: [&str; 2] = ["ignore", "should_panic"];
const RAW_MACROS: [&str; 2] = ["proptest", "prop_state_machine"];
const JUDGING_METHODS: [&str; 3] = ["model", "check", "reached"];
/// Paths that end in one of these pairs read a clock, sleep, or read the
/// environment.
const IMPURE_CALLS: [(&str, &str); 6] = [
    ("Instant", "now"),
    ("SystemTime", "now"),
    ("thread", "sleep"),
    ("env", "var"),
    ("env", "vars"),
    ("env", "var_os"),
];
const RANDOM_CRATES: [&str; 3] = ["rand", "fastrand", "getrandom"];
const RANDOM_FUNCTIONS: [&str; 2] = ["thread_rng", "random"];

impl EarlyLintPass for OracleFiles {
    fn check_attribute(&mut self, cx: &EarlyContext<'_>, attribute: &Attribute) {
        if !self.in_oracle_file(cx, attribute.span) {
            return;
        }
        let Some(name) = last_segment(attribute) else {
            return;
        };

        if TEST_ATTRIBUTES.contains(&name.as_str()) {
            report(
                cx,
                ORCKALES_UNIT_TEST,
                attribute.span,
                "a plain test in an oracle file",
                "declare it with `oracle_property!`, or move it to a file that is not an oracle file",
            );
        }
        if DISABLING_ATTRIBUTES.contains(&name.as_str()) {
            report(
                cx,
                ORCKALES_DISABLED,
                attribute.span,
                "an oracle file must not disable or invert a test",
                "remove the attribute; a property that cannot pass yet belongs in an issue, not in the tests",
            );
        }
    }

    fn check_mac(&mut self, cx: &EarlyContext<'_>, call: &MacCall) {
        if !self.in_oracle_file(cx, call.span()) {
            return;
        }

        let name = call
            .path
            .segments
            .last()
            .map(|segment| segment.ident.name.to_string());
        if name.is_some_and(|name| RAW_MACROS.contains(&name.as_str())) {
            report_raw_proptest(cx, call.span());
        }
    }

    fn check_expr(&mut self, cx: &EarlyContext<'_>, expression: &Expr) {
        let ExprKind::Path(_, path) = &expression.kind else {
            return;
        };
        if !self.in_oracle_file(cx, expression.span) {
            return;
        }

        let names = names(path);
        if names.len() >= 2 && names[names.len() - 2] == "TestRunner" {
            report_raw_proptest(cx, expression.span);
        }
    }

    fn check_item(&mut self, cx: &EarlyContext<'_>, item: &Item) {
        let ItemKind::Impl(implementation) = &item.kind else {
            return;
        };
        let of_oracle = implementation.of_trait.as_ref().is_some_and(|of_trait| {
            names(&of_trait.trait_ref.path)
                .last()
                .is_some_and(|name| name == "Oracle")
        });
        if !of_oracle || !self.in_oracle_file(cx, item.span) {
            return;
        }

        for method in &implementation.items {
            let AssocItemKind::Fn(function) = &method.kind else {
                continue;
            };
            if !JUDGING_METHODS.contains(&function.ident.name.as_str()) {
                continue;
            }

            let mut impure = Impure { cx };
            visit::walk_assoc_item(
                &mut impure,
                method,
                visit::AssocCtxt::Impl { of_trait: true },
            );
        }
    }
}

/// Finds the impure calls in the body of a judging method.
struct Impure<'a, 'b> {
    cx: &'a EarlyContext<'b>,
}

impl<'ast> Visitor<'ast> for Impure<'_, '_> {
    fn visit_expr(&mut self, expression: &'ast Expr) {
        if let ExprKind::Path(_, path) = &expression.kind
            && is_impure(&names(path))
        {
            report(
                self.cx,
                ORCKALES_IMPURE_MODEL,
                expression.span,
                "the model and the check must give the same judgment for the same history",
                "take the value from the history or from the trace instead",
            );
        }

        visit::walk_expr(self, expression);
    }
}

/// Whether a line of `source` starts with a call of the property macro. A
/// comment or a doc comment that names the macro does not count.
fn declares_property(source: &str) -> bool {
    source
        .lines()
        .map(str::trim_start)
        .any(|line| PROPERTY_MACROS.iter().any(|call| line.starts_with(call)))
}

fn is_impure(names: &[String]) -> bool {
    let first = names.first().map(String::as_str).unwrap_or_default();
    let last = names.last().map(String::as_str).unwrap_or_default();
    if RANDOM_CRATES.contains(&first) || RANDOM_FUNCTIONS.contains(&last) {
        return true;
    }
    if names.len() < 2 {
        return false;
    }

    let owner = names[names.len() - 2].as_str();

    IMPURE_CALLS.contains(&(owner, last))
}

fn names(path: &Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|segment| segment.ident.name.to_string())
        .collect()
}

fn last_segment(attribute: &Attribute) -> Option<String> {
    let AttrKind::Normal(normal) = &attribute.kind else {
        return None;
    };

    names(&normal.item.path).pop()
}

fn report_raw_proptest(cx: &EarlyContext<'_>, span: Span) {
    report(
        cx,
        ORCKALES_RAW_PROPTEST,
        span,
        "a generated test outside `oracle_property!` in an oracle file",
        "declare it with `oracle_property!`, which needs the law record, a calibration, and reach",
    );
}

fn report(
    cx: &EarlyContext<'_>,
    lint: &'static rustc_lint::Lint,
    span: Span,
    message: &'static str,
    help: &'static str,
) {
    cx.emit_span_lint(
        lint,
        span,
        DiagDecorator(|diagnostic| {
            diagnostic.primary_message(message);
            diagnostic.help(help);
        }),
    );
}

impl OracleFiles {
    /// Whether `span` is in a file that declares a property.
    fn in_oracle_file(&mut self, cx: &EarlyContext<'_>, span: Span) -> bool {
        let file = cx.sess().source_map().lookup_source_file(span.lo());

        *self
            .declares_property
            .entry(file.start_pos)
            .or_insert_with(|| {
                file.src
                    .as_ref()
                    .is_some_and(|source| declares_property(source))
            })
    }
}

#[test]
fn ui() {
    dylint_testing::ui_test(env!("CARGO_PKG_NAME"), "ui");
}
