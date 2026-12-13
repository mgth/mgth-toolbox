// SPDX-License-Identifier: GPL-3.0-or-later

use crate::Catalogs;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Write};

// Scan the original bytes once. Braces are ASCII, so both boundaries of
// each name are also UTF-8 character boundaries. An inner opening brace
// leaves any previous unmatched opening brace as literal text.
fn parameters(template: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut start = None;
    template.bytes().enumerate().filter_map(move |(i, byte)| {
        match byte {
            b'{' => start = Some(i),
            b'}' => {
                let open = start.take()?;
                let name = &template[open + 1..i];
                if !name.is_empty() && !name.contains(char::is_whitespace) {
                    return Some((open, name));
                }
            }
            _ => {}
        }
        None
    })
}

pub(super) fn names(template: &str) -> BTreeSet<&str> {
    parameters(template).map(|(_, name)| name).collect()
}

fn substitute<'a>(template: &str, lookup: impl Fn(&str) -> Option<&'a dyn Display>) -> String {
    let mut output = String::with_capacity(template.len());
    let mut cursor = 0;
    for (open, name) in parameters(template) {
        if let Some(value) = lookup(name) {
            output.push_str(&template[cursor..open]);
            write!(output, "{value}").expect("formatting into a string");
            cursor = open + name.len() + 2;
        }
    }
    output.push_str(&template[cursor..]);
    output
}

/// Replace named parameters such as `{path}` without expanding inserted text.
///
/// Names are case-sensitive and contain at least one character, excluding
/// braces and whitespace. Unknown parameters and unmatched braces are kept.
/// With `{{path}}`, the outer braces remain around the replacement.
/// Repeated arguments use the last supplied value.
pub fn fill(template: &str, args: &[(&str, &dyn Display)]) -> String {
    substitute(template, |name| {
        args.iter().rev().find(|(k, _)| *k == name).map(|(_, v)| *v)
    })
}

/// A key and its owned arguments for rendering again after a locale change.
/// Values are converted to strings when supplied. Locale-sensitive formatting
/// of numbers and dates remains the caller's responsibility.
#[derive(Clone, Debug)]
pub struct Message {
    key: String,
    args: BTreeMap<String, String>,
}

impl Message {
    /// Prepare a message without choosing a language.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            args: BTreeMap::new(),
        }
    }

    /// Set an argument, replacing any previous value for this name.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, value: impl ToString) -> Self {
        self.args.insert(name.into(), value.to_string());
        self
    }

    /// Look up the template with [`Catalogs::tr`] and apply [`fill`]'s rules.
    pub fn render(&self, catalogs: &Catalogs, locale: &str) -> String {
        substitute(catalogs.tr(locale, &self.key), |name| {
            self.args.get(name).map(|v| v as &dyn Display)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_and_validation_share_the_same_grammar() {
        let template = "☀ {{α}} {} { } {x y} {α}{β} {";
        assert_eq!(names(template), BTreeSet::from(["α", "β"]));
        assert_eq!(
            fill(template, &[("α", &"{β}"), ("β", &42), ("x y", &0)]),
            "☀ {{β}} {} { } {x y} {β}42 {"
        );
    }

    #[test]
    fn later_arguments_override_previous_ones() {
        let catalogs = Catalogs::from_json("en", &[("en", r#"{"k":"{n}"}"#)]).unwrap();
        let message = Message::new("k").with("n", 1).with("n", 2);
        assert_eq!(message.render(&catalogs, "en"), "2");
        assert_eq!(fill("{n}", &[("n", &1), ("n", &2)]), "2");
    }
}
