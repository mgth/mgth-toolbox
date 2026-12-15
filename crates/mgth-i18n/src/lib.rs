// SPDX-License-Identifier: GPL-3.0-or-later
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod locale;
mod message;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub use locale::LocaleMatch;
pub use message::fill;

/// An error loading or validating a catalog. The diagnostic includes the
/// offending locale and, for translation checks, the message key.
#[derive(Debug)]
pub struct CatalogError(String);

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CatalogError {}

#[derive(Debug)]
struct Catalog {
    tag: String,
    normalized: String,
    messages: BTreeMap<String, String>,
}

/// Owned catalogs in preference order, with a designated fallback.
///
/// Store a set in a [`std::sync::LazyLock`] to parse embedded JSON on the
/// first lookup. Each caller chooses its locale independently.
#[derive(Debug)]
pub struct Catalogs {
    catalogs: Vec<Catalog>,
    fallback: usize,
}

impl Catalogs {
    /// Load pairs of locale tags and JSON objects mapping keys to strings.
    /// The fallback tag must appear verbatim among the sources.
    ///
    /// Partial translations are allowed for runtime lookup. Call
    /// [`Self::validate`] in a test to require complete catalogs.
    ///
    /// # Errors
    ///
    /// Returns an error for an absent fallback, an empty or duplicate locale
    /// after normalization, malformed JSON, duplicate keys or non-string values.
    pub fn from_json(fallback: &str, sources: &[(&str, &str)]) -> Result<Self, CatalogError> {
        let mut catalogs = Vec::with_capacity(sources.len());
        let mut seen = BTreeSet::new();
        for &(tag, source) in sources {
            let normalized = locale::normalize(tag);
            if normalized.is_empty() {
                return Err(CatalogError(format!("empty locale tag {tag:?}")));
            }
            if !seen.insert(normalized.clone()) {
                return Err(CatalogError(format!("duplicate locale {tag:?}")));
            }
            let messages = parse(source)
                .map_err(|err| CatalogError(format!("invalid catalog {tag:?}: {err}")))?;
            catalogs.push(Catalog {
                tag: tag.into(),
                normalized,
                messages,
            });
        }
        let fallback = catalogs
            .iter()
            .position(|c| c.tag == fallback)
            .ok_or_else(|| CatalogError(format!("missing fallback locale {fallback:?}")))?;
        Ok(Self { catalogs, fallback })
    }

    fn catalog(&self, locale: &str) -> Option<&Catalog> {
        self.catalogs.iter().find(|c| c.tag == locale)
    }

    /// Look up an exact locale and key, then try the fallback catalog.
    /// `None` means that neither catalog has the key, which a translation
    /// equal to its key cannot express through [`Self::tr`].
    /// For regional matching, call [`Self::resolve`] first.
    pub fn get(&self, locale: &str, key: &str) -> Option<&str> {
        self.catalog(locale)
            .and_then(|c| c.messages.get(key))
            .or_else(|| self.catalogs[self.fallback].messages.get(key))
            .map(String::as_str)
    }

    /// Like [`Self::get`], with the key itself when no catalog has it.
    /// The result is borrowed and lookup allocates nothing.
    pub fn tr<'a>(&'a self, locale: &str, key: &'a str) -> &'a str {
        self.get(locale, key).unwrap_or(key)
    }

    /// Iterate over the exact locale's own keys in lexical order.
    /// An unknown locale yields an empty iterator.
    pub fn keys<'a>(&'a self, locale: &str) -> impl Iterator<Item = &'a str> + use<'a> {
        self.catalog(locale)
            .into_iter()
            .flat_map(|c| c.messages.keys().map(String::as_str))
    }

    /// Check all catalogs against the fallback in source order. A translation
    /// can repeat or reorder named parameters.
    ///
    /// # Errors
    ///
    /// Reports the first missing key, extra key, blank translation or
    /// differing set of parameter names, including the location of the issue.
    pub fn validate(&self) -> Result<(), CatalogError> {
        let base = &self.catalogs[self.fallback].messages;
        let expected: BTreeMap<_, _> = base
            .iter()
            .map(|(key, text)| (key, message::names(text)))
            .collect();
        for Catalog { tag, messages, .. } in &self.catalogs {
            for (key, names) in &expected {
                let text = messages
                    .get(*key)
                    .ok_or_else(|| CatalogError(format!("{tag}: missing key {key:?}")))?;
                if text.trim().is_empty() {
                    return Err(CatalogError(format!(
                        "{tag}: empty translation for {key:?}"
                    )));
                }
                let actual = message::names(text);
                if actual != *names {
                    return Err(CatalogError(format!(
                        "{tag}: placeholders for {key:?}: expected {names:?}, found {actual:?}"
                    )));
                }
            }
            if let Some(key) = messages.keys().find(|key| !base.contains_key(*key)) {
                return Err(CatalogError(format!("{tag}: extra key {key:?}")));
            }
        }
        Ok(())
    }
}

// Deserializing directly into a map would silently overwrite repeated keys.
fn parse(source: &str) -> serde_json::Result<BTreeMap<String, String>> {
    use serde::de::{Deserializer, Error, MapAccess, Visitor};

    struct Entries;
    impl<'de> Visitor<'de> for Entries {
        type Value = BTreeMap<String, String>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a JSON object mapping keys to strings")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut messages = BTreeMap::new();
            while let Some(key) = map.next_key::<String>()? {
                if messages.contains_key(&key) {
                    return Err(A::Error::custom(format!("duplicate key {key:?}")));
                }
                messages.insert(key, map.next_value::<String>()?);
            }
            Ok(messages)
        }
    }

    let mut json = serde_json::Deserializer::from_str(source);
    let entries = json.deserialize_map(Entries)?;
    json.end()?;
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_escaped_duplicate_keys_and_trailing_values() {
        for json in [r#"{"a":"x","\u0061":"y"}"#, "{} {}", "[]"] {
            let error = Catalogs::from_json("en", &[("en", json)]).unwrap_err();
            assert!(error.to_string().contains("en"));
        }
    }

    #[test]
    fn validation_reports_expected_and_actual_parameters() {
        let catalogs = Catalogs::from_json(
            "en",
            &[
                ("fr", r#"{"file":"{nom}"}"#),
                ("en", r#"{"file":"{name}"}"#),
            ],
        )
        .unwrap();
        let error = catalogs.validate().unwrap_err().to_string();
        for detail in ["fr", "file", "nom", "name"] {
            assert!(error.contains(detail), "{error}");
        }
    }
}
