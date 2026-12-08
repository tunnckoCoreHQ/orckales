use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_outside::greet;

struct Greeting;

impl Oracle for Greeting {
    type History = String;
    type Expected = String;

    fn model(&self, name: &String, _trace: &Trace) -> String {
        format!("good day, {name}")
    }

    fn driver(&self, name: &String, observe: &mut Observer) {
        observe.observe("greeting", greet(name));
    }

    fn check(&self, _name: &String, trace: &Trace, expected: &String) -> Verdict {
        differs(
            "greeting",
            "greeting",
            trace.first("greeting"),
            Some(expected),
        )
    }
}

oracle_property!(
    greeting,
    Property {
        id: "greeting",
        law: Law {
            statement: "greet(name) is the greeting, a comma, and the name",
            authority: "the doc comment of `greet` in src/lib.rs",
            limits: "names of at most 8 letters",
        },
        owns: &["src/lib.rs"],
        oracle: Greeting,
        histories: Histories::generated("[a-z]{0,8}").fixed_seeds(&[1]).fixed(
            "a name",
            "ada".to_string(),
            &[]
        ),
        work: None,
    }
    .calibrate_trace(
        "no greeting",
        "greeting",
        HistoryRef::Fixed("a name"),
        |trace, _| { trace.replace("greeting", "") }
    )
);
