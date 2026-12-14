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
    /// Return the original catalog tag matching `requested`, or the fallback.
    /// Matching ignores outer whitespace, ASCII case and POSIX suffixes such as
    /// `.UTF-8` or `@euro`, and treats underscores and hyphens alike.
    /// Tags are normalized without full BCP 47 validation.
    pub fn resolve(&self, requested: &str, policy: LocaleMatch) -> &str {
        self.resolve_preferred([requested], policy)
    }

    /// Apply [`Self::resolve`]'s matching rules to each preference in turn.
    /// The first match wins, even when it explicitly selects the fallback.
    /// If no preference matches, return the fallback catalog tag.
    pub fn resolve_preferred(
        &self,
        locales: impl IntoIterator<Item = impl AsRef<str>>,
        policy: LocaleMatch,
    ) -> &str {
        for requested in locales {
            let tag = normalize(requested.as_ref());
            if let Some(exact) = self.catalogs.iter().find(|c| c.normalized == tag) {
                return &exact.tag;
            }
            if policy == LocaleMatch::Language
                && let Some(language) = self
                    .catalogs
                    .iter()
                    .find(|c| primary(&c.normalized) == primary(&tag))
            {
                return &language.tag;
            }
        }
        &self.catalogs[self.fallback].tag
    }

    /// Resolve the system's preferred locales in order, or return the
    /// fallback tag if detection fails. This queries the OS on each call.
    pub fn system_locale(&self, policy: LocaleMatch) -> &str {
        self.resolve_preferred(sys_locale::get_locales(), policy)
    }
}
