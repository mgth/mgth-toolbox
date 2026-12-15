// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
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

/// Replace named parameters such as `{path}` without expanding inserted text.
///
/// Names are case-sensitive and contain at least one character, excluding
/// braces and whitespace. Unknown parameters and unmatched braces are kept.
/// With `{{path}}`, the outer braces remain around the replacement.
/// Repeated arguments use the last supplied value.
pub fn fill(template: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut output = String::with_capacity(template.len());
    let mut cursor = 0;
    for (open, name) in parameters(template) {
        if let Some((_, value)) = args.iter().rev().find(|(k, _)| *k == name) {
            output.push_str(&template[cursor..open]);
            write!(output, "{value}").expect("formatting into a string");
            cursor = open + name.len() + 2;
        }
    }
    output.push_str(&template[cursor..]);
    output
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
        assert_eq!(fill("{n}", &[("n", &1), ("n", &2)]), "2");
    }
}
