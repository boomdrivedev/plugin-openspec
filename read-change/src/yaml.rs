//! OpenSpec's YAML files, read for one key at a time.

use serde_yaml_ng::Value;
use std::io::ErrorKind;
use std::path::Path;

/// The YAML of the file at `path`, `None` where there is no such file.
pub fn read(path: &Path) -> Result<Option<Value>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{} could not be read: {error}", shown(path))),
    };
    serde_yaml_ng::from_str(&text)
        .map(Some)
        .map_err(|error| format!("{} is not YAML: {error}", shown(path)))
}

/// The path as the tree names it.
pub fn shown(path: &Path) -> String {
    path.strip_prefix(".").unwrap_or(path).display().to_string()
}

/// The string that `keys` lead to, one mapping inside another.
pub fn text<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .try_fold(value, |value, key| value.get(key))?
        .as_str()
}
