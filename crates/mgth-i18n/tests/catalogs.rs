// SPDX-License-Identifier: GPL-3.0-or-later

use mgth_i18n::{Catalogs, LocaleMatch, Message, fill};

#[test]
fn each_catalog_set_owns_its_translations_and_fallback() {
    let sources = [("it", r#"{"next":"Avanti"}"#), ("en", r#"{"next":"Next"}"#)];
    let a = Catalogs::from_json("en", &sources).unwrap();
    let b = Catalogs::from_json(
        "it",
        &[
            ("it", r#"{"next":"Continua"}"#),
            ("en", r#"{"next":"Continue"}"#),
        ],
    )
    .unwrap();

    assert_eq!(a.tr("en", "next"), "Next");
    assert_eq!(b.tr("en", "next"), "Continue");
    assert_eq!(b.tr("de", "next"), "Continua");
    assert_eq!(a.tr("de", "next"), "Next");
    assert_eq!(a.tr("it", "next"), "Avanti");
}

#[test]
fn fallback_does_not_hide_missing_entries_during_validation() {
    let catalogs = Catalogs::from_json(
        "es",
        &[
            ("es", r#"{"save":"Guardar","exit":"Salir"}"#),
            ("da", r#"{"exit":"Afslut"}"#),
        ],
    )
    .unwrap();
    assert_eq!(catalogs.tr("da", "exit"), "Afslut");
    assert_eq!(catalogs.tr("da", "save"), "Guardar");
    assert_eq!(catalogs.tr("da", "preview"), "preview");
    assert_eq!(catalogs.keys("da").collect::<Vec<_>>(), ["exit"]);
    assert!(catalogs.keys("cs").next().is_none());
    assert!(catalogs.validate().is_err());
}

#[test]
fn validation_checks_actual_parameter_names_and_nonempty_values() {
    let base = ("en", r#"{"greeting":"Hello, {name}!"}"#);
    for translation in [
        r#"{"greeting":"Salut, {user} !"}"#,
        r#"{"greeting":"Salut !"}"#,
        r#"{"greeting":"Salut, {name} {title} !"}"#,
        r#"{"greeting":"Salut, {name} !","extra":"!"}"#,
    ] {
        let catalogs = Catalogs::from_json("en", &[base, ("fr", translation)]).unwrap();
        assert!(catalogs.validate().is_err(), "{translation}");
    }

    let blank = Catalogs::from_json("en", &[("en", r#"{"tip":"  \t "}"#)]).unwrap();
    assert!(blank.validate().is_err());
}

#[test]
fn validation_allows_translations_to_repeat_a_field() {
    let catalogs = Catalogs::from_json(
        "en",
        &[
            ("en", r#"{"note":"{label} is ready. Click to open."}"#),
            (
                "es",
                r#"{"note":"{label} está listo. Pulsa {label} para abrirlo."}"#,
            ),
        ],
    )
    .unwrap();
    catalogs.validate().unwrap();
    let note = Message::new("note").with("label", "A");
    assert_eq!(
        note.render(&catalogs, "es"),
        "A está listo. Pulsa A para abrirlo."
    );
}

#[test]
fn a_queued_message_follows_locale_changes_without_reprocessing_its_values() {
    let catalogs = Catalogs::from_json(
        "en",
        &[
            ("en", r#"{"line":"{item} × {qty}"}"#),
            ("ja", r#"{"line":"{qty}個の「{item}」"}"#),
        ],
    )
    .unwrap();
    catalogs.validate().unwrap();

    let queued = Message::new("line").with("item", "🍵 {qty}").with("qty", 7);
    assert_eq!(queued.render(&catalogs, "ja"), "7個の「🍵 {qty}」");
    assert_eq!(queued.render(&catalogs, "en"), "🍵 {qty} × 7");
    assert_eq!(queued.render(&catalogs, "ja"), "7個の「🍵 {qty}」");
}

#[test]
fn substitution_preserves_unmatched_braces_and_unknown_fields() {
    let template = "} {a}{b} {missing} {a} {{b}} {";
    let result = "} {b}ß {missing} {b} {ß} {";
    assert_eq!(fill(template, &[("a", &"{b}"), ("b", &"ß")]), result);
    assert_eq!(fill(template, &[("b", &"ß"), ("a", &"{b}")]), result);
}

#[test]
fn exact_region_precedes_language_and_declaration_order_breaks_ties() {
    let catalogs =
        Catalogs::from_json("de", &[("es-MX", "{}"), ("de", "{}"), ("es-AR", "{}")]).unwrap();
    for policy in [LocaleMatch::Exact, LocaleMatch::Language] {
        assert_eq!(catalogs.resolve("ES_ar.UTF-8", policy), "es-AR");
        assert_eq!(catalogs.resolve("es_MX@custom", policy), "es-MX");
        assert_eq!(catalogs.resolve("nl-NL", policy), "de");
    }
    assert_eq!(catalogs.resolve("es-CL", LocaleMatch::Exact), "de");
    assert_eq!(catalogs.resolve("es-CL", LocaleMatch::Language), "es-MX");
}

#[test]
fn preferences_skip_unsupported_languages_but_respect_an_explicit_fallback() {
    let catalogs = Catalogs::from_json("pl", &[("pl", "{}"), ("ko", "{}")]).unwrap();
    assert_eq!(
        catalogs.resolve_preferred(["C", "hu", "ko_KR", "pl"], LocaleMatch::Language),
        "ko"
    );
    assert_eq!(
        catalogs.resolve_preferred(["pl", "ko"], LocaleMatch::Exact),
        "pl"
    );
    assert_eq!(
        catalogs.resolve_preferred(std::iter::empty::<&str>(), LocaleMatch::Language),
        "pl"
    );
}

#[test]
fn loading_rejects_ambiguous_sources_and_malformed_catalogs() {
    assert!(Catalogs::from_json("en", &[("fr", "{}")]).is_err());
    assert!(Catalogs::from_json("en-GB", &[("en-GB", "{}"), ("en_gb", "{}")]).is_err());
    for invalid in [r#"{"a":"one","a":"two"}"#, r#"{"a":42}"#, r#"{"a":"#] {
        assert!(
            Catalogs::from_json("en", &[("en", invalid)]).is_err(),
            "{invalid}"
        );
    }
}
