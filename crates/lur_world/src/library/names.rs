//! Typed library names in data files. A `MatName` reads as a plain string,
//! and while `recording` runs it also notes the name, so a reader can learn
//! which strings in a file were parsed as materials (`worldload::reach`)
//! instead of guessing from every string that happens to equal one.

use std::cell::RefCell;

std::thread_local! {
    static SEEN: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// Run `f`, and return with its result every `MatName` it parsed, in order.
pub fn recording<T>(f: impl FnOnce() -> T) -> (T, Vec<String>) {
    let outer = SEEN.with(|s| s.borrow_mut().replace(Vec::new()));
    let out = f();
    let seen = SEEN.with(|s| std::mem::replace(&mut *s.borrow_mut(), outer)).unwrap_or_default();
    (out, seen)
}

/// For `#[serde(deserialize_with)]` on a field whose string values are all
/// material names but which keeps its own shape (a structure's slot map, a
/// list per district): every string value under it is recorded, map keys
/// are not.
pub fn record_mats<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned>(d: D) -> Result<T, D::Error> {
    fn walk(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            serde_json::Value::Object(o) => o.values().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let v = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
    SEEN.with(|seen| {
        if let Some(out) = seen.borrow_mut().as_mut() {
            walk(&v, out);
        }
    });
    serde_json::from_value(v).map_err(serde::de::Error::custom)
}

/// A material's name in a data file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
#[serde(transparent)]
pub struct MatName(pub String);

impl<'de> serde::Deserialize<'de> for MatName {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        SEEN.with(|seen| {
            if let Some(v) = seen.borrow_mut().as_mut() {
                v.push(s.clone());
            }
        });
        Ok(MatName(s))
    }
}

impl MatName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for MatName {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for MatName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for MatName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl From<&str> for MatName {
    fn from(s: &str) -> MatName {
        MatName(s.to_string())
    }
}

impl From<String> for MatName {
    fn from(s: String) -> MatName {
        MatName(s)
    }
}

impl std::fmt::Display for MatName {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl PartialEq<str> for MatName {
    fn eq(&self, o: &str) -> bool {
        self.0 == o
    }
}

impl PartialEq<&str> for MatName {
    fn eq(&self, o: &&str) -> bool {
        self.0 == *o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_records_material_names() {
        #[derive(serde::Deserialize)]
        struct E {
            rock: MatName,
            name: String,
            more: Vec<MatName>,
        }
        let (e, seen) = recording(|| serde_json::from_str::<E>(r#"{"rock": "basalt", "name": "Harlow", "more": ["ash", "tuff"]}"#).unwrap());
        assert_eq!(&*e.rock, "basalt");
        assert_eq!(e.name, "Harlow");
        assert_eq!(e.more.len(), 2);
        assert_eq!(seen, ["basalt", "ash", "tuff"]);
        // Outside `recording` nothing is kept.
        let _ = serde_json::from_str::<MatName>(r#""ash""#).unwrap();
        assert_eq!(recording(|| ()).1, Vec::<String>::new());
    }
}
