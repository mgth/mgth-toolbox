// SPDX-License-Identifier: GPL-3.0-or-later

use mgth_i18n::{CatalogError, Catalogs, LocaleMatch, Message};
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
    let greeting = Message::new("hello").with("name", "Ada");
    for preference in ["en", "fr_CA.UTF-8"] {
        let locale = TEXT.resolve(preference, LocaleMatch::Language);
        println!("{}", greeting.render(&TEXT, locale));
    }
    Ok(())
}
