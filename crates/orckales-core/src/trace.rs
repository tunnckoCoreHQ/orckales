//! Observations: the public facts a driver records, as data.

use serde::Serialize;
use serde_json::Value;

/// The checkpoint under which a driver reports a declared state it entered.
pub const REACH: &str = "reach";

/// One recorded public fact, at the checkpoint where the contract owes it.
/// Two observations are equal when their values are the same data, with a
/// float as its bit pattern: `0.0` is not `-0.0`.
#[derive(Clone, Debug, Serialize)]
pub struct Observation {
    pub checkpoint: String,
    pub value: Value,
}

impl PartialEq for Observation {
    fn eq(&self, other: &Self) -> bool {
        self.checkpoint == other.checkpoint && same(&self.value, &other.value)
    }
}

/// The ordered observations of one history.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Trace(Vec<Observation>);

impl Trace {
    pub fn new(observations: Vec<Observation>) -> Self {
        Self(observations)
    }

    pub fn observations(&self) -> &[Observation] {
        &self.0
    }

    /// Every value recorded at `checkpoint`, in order.
    pub fn at(&self, checkpoint: &str) -> Vec<&Value> {
        self.0
            .iter()
            .filter(|observation| observation.checkpoint == checkpoint)
            .map(|observation| &observation.value)
            .collect()
    }

    /// The first value recorded at `checkpoint`.
    pub fn first(&self, checkpoint: &str) -> Option<&Value> {
        self.0
            .iter()
            .find(|observation| observation.checkpoint == checkpoint)
            .map(|observation| &observation.value)
    }

    /// A copy whose first observation at `checkpoint` holds `value`, or `None`
    /// when the trace has no such observation. A calibration corrupts a trace
    /// with it.
    pub fn replace(&self, checkpoint: &str, value: impl Serialize) -> Option<Trace> {
        let position = self
            .0
            .iter()
            .position(|observation| observation.checkpoint == checkpoint)?;

        let mut corrupted = self.clone();
        corrupted.0[position].value = encode(checkpoint, value);

        Some(corrupted)
    }

    /// The declared states the driver reported with [`Observer::reach`].
    pub fn reached(&self) -> Vec<String> {
        self.at(REACH)
            .into_iter()
            .filter_map(|state| state.as_str().map(str::to_string))
            .collect()
    }
}

/// What a driver records observations with. It returns nothing, so a driver
/// cannot decide a verdict.
#[derive(Default)]
pub struct Observer {
    observations: Vec<Observation>,
}

impl Observer {
    /// Records one public fact at `checkpoint`.
    ///
    /// # Panics
    ///
    /// Panics when `value` does not serialize to JSON data.
    pub fn observe(&mut self, checkpoint: &str, value: impl Serialize) {
        self.observations.push(Observation {
            checkpoint: checkpoint.to_string(),
            value: encode(checkpoint, value),
        });
    }

    /// Reports that the history entered the declared state `state`.
    pub fn reach(&mut self, state: &str) {
        self.observe(REACH, state);
    }

    pub(crate) fn into_trace(self) -> Trace {
        Trace(self.observations)
    }
}

pub(crate) fn encode(checkpoint: &str, value: impl Serialize) -> Value {
    match serde_json::to_value(value) {
        Ok(value) => value,
        Err(error) => panic!("observation at \"{checkpoint}\" is not data: {error}"),
    }
}

/// The data of a float, for an observation or for a value given to
/// `differs`. JSON has no number for NaN or for an infinity, and a plain
/// `f64` records each of them as `null`. This records them as the texts
/// `NaN`, `inf`, and `-inf`, and every other float as its number, which
/// keeps the sign of zero.
pub fn float(value: f64) -> Value {
    if value.is_finite() {
        return Value::from(value);
    }

    Value::String(value.to_string())
}

/// Whether `left` and `right` are the same data. Two floats are the same when
/// their bit patterns are, so `0.0` is not `-0.0`.
pub(crate) fn same(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(left), Value::Number(right)) if left.is_f64() && right.is_f64() => {
            left.as_f64().map(f64::to_bits) == right.as_f64().map(f64::to_bits)
        }
        (Value::Array(left), Value::Array(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right)
                    .all(|(left, right)| same(left, right))
        }
        (Value::Object(left), Value::Object(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .all(|(key, value)| right.get(key).is_some_and(|other| same(value, other)))
        }
        _ => left == right,
    }
}

/// The result of `run`, or the message of its panic, so a driver can record
/// a panic that the contract owes as an observation.
pub fn caught<T>(run: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).map_err(panic_text)
}

pub(crate) fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        return text.to_string();
    }
    if let Some(text) = payload.downcast_ref::<String>() {
        return text.clone();
    }

    "a panic without a message".to_string()
}
