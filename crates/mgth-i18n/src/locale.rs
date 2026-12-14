// SPDX-License-Identifier: GPL-3.0-or-later

use crate::Catalogs;

/// Policy for matching a requested locale to a catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocaleMatch {
    /// Require identical normalized tags.
    Exact,
    /// Prefer an exact match, then the first catalog in source order
    /// sharing the primary language subtag.
    Language,
}

pub(super) fn normalize(tag: &str) -> String {
    tag.trim()
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .replace('_', "-")
        .to_ascii_lowercase()
}

fn primary(tag: &str) -> &str {
    tag.split_once('-').map_or(tag, |(language, _)| language)
}

impl Catalogs {
    /// Return the original catalog tag matching `requested`, or `None` when
    /// no catalog fits. Matching ignores outer whitespace, ASCII case and
    /// POSIX suffixes such as `.UTF-8` or `@euro`, and treats underscores and
    /// hyphens alike. Tags are normalized without full BCP 47 validation.
    ///
    /// For an ordered list of preferences, take the first that matches:
    /// `preferences.iter().find_map(|tag| catalogs.find(tag, policy))`.
    pub fn find(&self, requested: &str, policy: LocaleMatch) -> Option<&str> {
        let tag = normalize(requested);
        let exact = self.catalogs.iter().find(|c| c.normalized == tag);
        let language = || {
            self.catalogs
                .iter()
                .filter(|_| policy == LocaleMatch::Language)
                .find(|c| primary(&c.normalized) == primary(&tag))
        };
        exact.or_else(language).map(|c| c.tag.as_str())
    }

    /// Like [`Self::find`], with the fallback catalog tag when nothing fits.
    pub fn resolve(&self, requested: &str, policy: LocaleMatch) -> &str {
        self.find(requested, policy)
            .unwrap_or(&self.catalogs[self.fallback].tag)
    }
}
