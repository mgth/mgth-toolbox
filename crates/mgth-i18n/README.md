# mgth-i18n

Use JSON translation catalogs in a CLI, library or GUI. Each `Catalogs` value
owns its translations. Callers choose a locale for each lookup, so two windows
or requests can use different languages in the same process.

## Quick start

From the repository root, run `cargo run --locked -p mgth-i18n --example greeting`.
Browse the API locally with `cargo doc --locked -p mgth-i18n --open`.
This crate is under development and has no registry release yet.

```rust
use mgth_i18n::{Catalogs, LocaleMatch, fill};

let text = Catalogs::from_json("en", &[
    ("en", r#"{"ready":"{name} is ready"}"#),
    ("fr", r#"{"ready":"{name} est prêt"}"#),
])?;
text.validate()?;

let locale = text.resolve("fr-CA", LocaleMatch::Language);
assert_eq!(fill(text.tr(locale, "ready"), &[("name", &"Atlas")]), "Atlas est prêt");
assert_eq!(fill(text.tr("en", "ready"), &[("name", &"Atlas")]), "Atlas is ready");
# Ok::<(), mgth_i18n::CatalogError>(())
```

## Loading and validating catalogs

Supply a fallback locale and a slice of (locale, JSON) pairs. Each document
maps string keys to string values. Use `include_str!` for files embedded at
compile time. Use `std::sync::LazyLock` to defer parsing until first use, as
in the greeting example.

Parsing and completeness are separate checks. Call `validate()` in a test to
catch missing or extra keys, empty translations and mismatched argument names.
A partial translation can still be used at runtime. `tr` tries the requested
catalog, then the fallback catalog, then returns the key itself. `get` follows
the same order and returns `None` for a key that neither catalog has.

```rust
use mgth_i18n::{Catalogs, fill};

let text = Catalogs::from_json("en", &[
    ("en", r#"{"track":"{name} — {n}"}"#),
    ("fr", "{}"),
])?;
assert!(text.validate().is_err());
let template = text.tr("fr", "track");
assert_eq!(fill(template, &[("name", &"Track {n}"), ("n", &2)]), "Track {n} — 2");
assert_eq!(text.tr("fr", "unknown"), "unknown");
assert_eq!(text.get("fr", "unknown"), None);
# Ok::<(), mgth_i18n::CatalogError>(())
```

## Locale selection

`resolve` maps a requested tag to a catalog tag, or to the fallback when no
catalog fits. `find` returns `None` in that case, so an ordered list of
preferences is `preferences.iter().find_map(|tag| text.find(tag, policy))`.
`LocaleMatch::Exact` compares normalized tags. `LocaleMatch::Language`
additionally tries the first catalog with the same primary language in
declaration order. Put the preferred regional variant first when several
share a language. Reading the host's preferences is left to the application.

`tr` and `get` take a catalog tag exactly as declared: any other spelling
reads the fallback catalog. Store the tag that `resolve` or `find` returned
and pass it to each lookup.

## Formatting

`fill` replaces the named arguments of a template. A replacement value is
inserted verbatim, even if it contains another placeholder. Missing arguments
stay visible. To follow a language change, keep the key and the argument
values and call `fill` again.
The formatter does not implement plural rules, number formatting or date
formatting. Supply those values in the form your application needs.

## Compatibility and license

Rust 1.94 or later, edition 2024. No UI toolkit or async runtime is required.
See the [changelog](https://github.com/mgth/mgth-toolbox/blob/main/crates/mgth-i18n/CHANGELOG.md)
and [GNU GPL](https://github.com/mgth/mgth-toolbox/blob/main/LICENSE), version 3
or any later version at your option (`GPL-3.0-or-later`).
