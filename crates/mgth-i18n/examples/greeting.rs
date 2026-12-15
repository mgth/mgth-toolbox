// SPDX-License-Identifier: GPL-3.0-or-later

use mgth_i18n::{CatalogError, Catalogs, LocaleMatch, fill};
use std::sync::LazyLock;

static TEXT: LazyLock<Catalogs> = LazyLock::new(|| {
    Catalogs::from_json(
        "en",
        &[
            ("en", r#"{"hello":"Hello, {name}!"}"#),
            ("fr", r#"{"hello":"Bonjour, {name} !"}"#),
        ],
    )
    .expect("valid embedded catalogs")
});

fn main() -> Result<(), CatalogError> {
    TEXT.validate()?;
    for preference in ["en", "fr_CA.UTF-8"] {
        let locale = TEXT.resolve(preference, LocaleMatch::Language);
        println!("{}", fill(TEXT.tr(locale, "hello"), &[("name", &"Ada")]));
    }
    Ok(())
}
