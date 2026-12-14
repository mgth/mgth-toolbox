# Changelog

## Unreleased

- Load JSON translation catalogs and check their keys and named arguments.
- Match a requested locale to a catalog, exactly or by primary language.
- Render named arguments in one pass.
- Add `Catalogs::get` and `Catalogs::find`, which report an absent key or an
  unmatched locale as `None`.
- Remove `Message`, `Catalogs::resolve_preferred` and `Catalogs::system_locale`,
  which no application used, and with them the `sys-locale` dependency.
