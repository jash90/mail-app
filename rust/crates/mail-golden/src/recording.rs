//! The files in `golden/`.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use mail_kernel::dates::{Clock, DateFormat};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../golden")
}

/// Every JSON file below `golden/`, by its path from there.
pub fn recorded_files() -> Vec<String> {
    fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).expect("a folder of golden data") {
            let path = entry.expect("an entry of the folder").path();
            if path.is_dir() {
                walk(&path, files);
            } else if path.extension().is_some_and(|it| it == "json") {
                files.push(path);
            }
        }
    }
    let root = golden_dir();
    let mut files = Vec::new();
    walk(&root, &mut files);
    files
        .iter()
        .map(|file| {
            let name = file.strip_prefix(&root).expect("a path below golden/");
            name.to_string_lossy().replace('\\', "/")
        })
        .collect()
}

/// What was recorded of one module.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recording {
    pub source: String,
    pub functions: BTreeMap<String, Vec<Case>>,
}

impl Recording {
    pub fn read(file: &str) -> Recording {
        let text = fs::read_to_string(golden_dir().join(file))
            .unwrap_or_else(|error| panic!("golden/{file}: {error}"));
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("golden/{file}: {error}"))
    }
}

/// One call of a function of the app.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub(crate) name: String,
    zone: Option<String>,
    locale: Option<String>,
    now: Option<Timestamp>,
    args: Map<String, Value>,
    #[serde(default, deserialize_with = "even_null")]
    pub(crate) result: Option<Value>,
    pub(crate) throws: Option<String>,
    pub(crate) difference: Option<String>,
}

/// Tells a recorded `null` from a missing field.
fn even_null<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

impl Case {
    /// An argument by its name in the app. One that was left out reads as null.
    pub fn arg<T: DeserializeOwned>(&self, name: &str) -> T {
        let value = self.args.get(name).cloned().unwrap_or(Value::Null);
        serde_json::from_value(value)
            .unwrap_or_else(|error| panic!("{self}: argument {name}: {error}"))
    }

    pub fn text(&self, name: &str) -> String {
        self.arg(name)
    }

    pub fn now(&self) -> Timestamp {
        self.now
            .unwrap_or_else(|| panic!("{self}: recorded without `now`"))
    }

    pub fn zone(&self) -> TimeZone {
        let name = self.zone.as_deref();
        let name = name.unwrap_or_else(|| panic!("{self}: recorded without a time zone"));
        TimeZone::get(name).unwrap_or_else(|error| panic!("{self}: {error}"))
    }

    pub fn clock(&self) -> Clock {
        Clock {
            now: self.now(),
            zone: self.zone(),
            format: DateFormat::for_locale(self.locale.as_deref().unwrap_or_default()),
        }
    }
}

impl std::fmt::Display for Case {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\"{}\"", self.name)?;
        for detail in [&self.zone, &self.locale].into_iter().flatten() {
            write!(f, " {detail}")?;
        }
        Ok(())
    }
}
