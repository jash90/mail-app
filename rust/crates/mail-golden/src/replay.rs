//! Runs the recorded cases of one function against the port.

use crate::{Case, Recording};
use jiff::Timestamp;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub struct Replay {
    title: String,
    cases: Vec<Case>,
    differences: BTreeMap<&'static str, Value>,
}

impl Replay {
    pub fn of(file: &str, function: &str) -> Replay {
        let title = format!("{function} in golden/{file}");
        let cases = Recording::read(file).functions.remove(function);
        Replay {
            cases: cases.unwrap_or_else(|| panic!("{title} is not recorded")),
            title,
            differences: BTreeMap::new(),
        }
    }

    /// What the port answers in a case that is marked as a known difference.
    pub fn differs(mut self, case: &'static str, answer: impl Into<Value>) -> Replay {
        self.differences.insert(case, answer.into());
        self
    }

    /// Compares what `view` makes of the recorded values instead of them.
    pub fn map(mut self, view: fn(&Value) -> Value) -> Replay {
        for case in &mut self.cases {
            case.result = case.result.as_ref().map(view);
        }
        self
    }

    /// The values that one argument takes over all cases.
    pub fn args(&self, name: &str) -> BTreeSet<String> {
        self.cases.iter().map(|case| case.text(name)).collect()
    }

    /// Fails with every case in which the port answers something else.
    pub fn run(self, port: impl Fn(&Case) -> Value) {
        let mut failures: Vec<String> = Vec::new();
        for case in &self.cases {
            if let Err(failure) = self.compare(case, &port(case)) {
                failures.push(format!("{case}: {failure}"));
            }
        }
        for name in self.differences.keys() {
            let is_marked = |case: &Case| case.name == *name && case.difference.is_some();
            if !self.cases.iter().any(is_marked) {
                failures.push(format!("\"{name}\": not marked as a difference"));
            }
        }
        assert!(
            failures.is_empty(),
            "{}: {} of {} cases fail\n{}",
            self.title,
            failures.len(),
            self.cases.len(),
            failures.join("\n")
        );
    }

    fn compare(&self, case: &Case, answer: &Value) -> Result<(), String> {
        let is_recorded = match (&case.result, &case.throws) {
            (Some(result), None) => same(result, answer),
            (None, Some(_)) => false,
            _ => return Err("needs either `result` or `throws`".into()),
        };
        let recorded = match &case.throws {
            Some(error) => format!("throws {error}"),
            None => format!("answers {}", case.result.as_ref().unwrap_or(&Value::Null)),
        };
        let expected = self.differences.get(case.name.as_str());
        match (&case.difference, expected) {
            (None, None) if is_recorded => Ok(()),
            (None, None) => Err(format!("the app {recorded}\n    the port answers {answer}")),
            (None, Some(_)) => Err("the test expects a difference that is not marked".into()),
            (Some(reason), None) => Err(format!("no answer in the test for: {reason}")),
            (Some(_), Some(_)) if is_recorded => Err("no longer a difference".into()),
            (Some(_), Some(expected)) if same(expected, answer) => Ok(()),
            (Some(_), Some(expected)) => Err(format!(
                "expected {expected}\n    the port answers {answer}"
            )),
        }
    }
}

/// Equal values, where one moment may be written in two ways.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, value)| b.get(key).is_some_and(|other| same(value, other)))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::String(a), Value::String(b)) if a != b => {
            matches!((a.parse::<Timestamp>(), b.parse::<Timestamp>()), (Ok(a), Ok(b)) if a == b)
        }
        _ => a == b,
    }
}
