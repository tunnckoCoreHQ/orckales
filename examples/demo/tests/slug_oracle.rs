use orckales_core::proptest::prelude::*;
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_demo::slug::slugify;

const ALREADY_A_SLUG: &str = "already a slug";
const HYPHEN_AT_AN_EDGE: &str = "hyphen at an edge";
const HYPHEN_RUN: &str = "hyphen run";
const NO_WORD: &str = "no word";

struct SlugText;

impl Oracle for SlugText {
    type History = String;
    type Expected = String;

    fn model(&self, input: &String, _trace: &Trace) -> String {
        words(input).join("-")
    }

    fn driver(&self, input: &String, observe: &mut Observer) {
        observe.observe("slug", slugify(input));
    }

    fn check(&self, _input: &String, trace: &Trace, expected: &String) -> Verdict {
        differs("slug", "slug text", trace.first("slug"), Some(expected))
    }

    fn reached(&self, input: &String, _trace: &Trace, expected: &String) -> Vec<String> {
        let only_slug_characters = input
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        let states = [
            (ALREADY_A_SLUG, !input.is_empty() && input == expected),
            (
                HYPHEN_AT_AN_EDGE,
                only_slug_characters && (input.starts_with('-') || input.ends_with('-')),
            ),
            (HYPHEN_RUN, only_slug_characters && input.contains("--")),
            (NO_WORD, expected.is_empty()),
        ];

        states
            .into_iter()
            .filter(|(_, entered)| *entered)
            .map(|(state, _)| state.to_string())
            .collect()
    }
}

/// The words of `input`: its runs of ASCII letters and digits, in lower case.
fn words(input: &str) -> Vec<String> {
    input
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// Inputs near the fast path's decision, then any text.
fn inputs() -> impl Strategy<Value = String> {
    prop_oneof!["[a-z0-9-]{0,12}", "[a-zA-Z0-9 _-]{0,16}", ".{0,16}"]
}

oracle_property!(
    slug_text,
    Property {
        id: "slug-text",
        law: Law {
            statement: "slugify(input) is the runs of ASCII letters and digits of input, in lower case, joined by single hyphens",
            authority: "the doc comment of `slugify` in examples/demo/src/slug.rs",
            limits: "inputs of at most 16 characters; it says nothing about allocation",
        },
        owns: &["src/slug.rs"],
        oracle: SlugText,
        histories: Histories::generated(inputs())
            .fixed_seeds(&[1, 2])
            .state(ALREADY_A_SLUG)
            .state(HYPHEN_AT_AN_EDGE)
            .state(HYPHEN_RUN)
            .measured(NO_WORD)
            .constructed("a slug with every kind of character", &[ALREADY_A_SLUG], |base| {
                let mut words = words(base);
                words.extend(["post".to_string(), "7".to_string()]);
                words.join("-")
            })
            .constructed("a slug between hyphens", &[HYPHEN_AT_AN_EDGE], |base| {
                format!("-{}-", words(base).join("-"))
            })
            .constructed("a slug before a hyphen", &[HYPHEN_AT_AN_EDGE], |base| {
                format!("a{}-", words(base).join("-"))
            })
            .constructed("two words around two hyphens", &[HYPHEN_RUN], |base| {
                format!("a{}--b", words(base).join("-"))
            })
            .fixed("the empty input", String::new(), &[NO_WORD]),
        // An input that is its own slug costs no character work. A change
        // that only loses that fast path gives the same slugs for more work.
        work: Some(1.0),
    }
    .calibrate_trace(
        "another slug",
        "slug text",
        HistoryRef::Constructed("a slug with every kind of character"),
        |trace, _| trace.replace("slug", "another-slug"),
    )
    .calibrate_driver(
        "the input in lower case",
        "slug text",
        HistoryRef::Constructed("two words around two hyphens"),
        |input, observe| observe.observe("slug", input.to_ascii_lowercase()),
    )
);
