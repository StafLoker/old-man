use oml::lang::{LANGUAGES, for_path};
use std::collections::HashSet;
use std::path::Path;

/// What every entry of `LANGUAGES` has to satisfy, so a new language fails here and not in a check.
#[test]
fn every_language_is_complete() {
    for language in &LANGUAGES {
        let name = language.name;

        assert!(!language.spec.functions.is_empty(), "{name}: functions");
        assert!(!language.spec.decisions.is_empty(), "{name}: decisions");
        assert!(!language.spec.calls.is_empty(), "{name}: calls");
        assert!(!language.shape.lists.is_empty(), "{name}: statement lists");
        assert!(!language.shape.locals.is_empty(), "{name}: locals");
        assert!(!language.shape.names.is_empty(), "{name}: plain names");
        assert!(
            !language.order.containers().is_empty(),
            "{name}: containers"
        );
        assert!(
            !language.order.functions().is_empty(),
            "{name}: order functions"
        );
        assert!(!language.extensions.is_empty(), "{name}: extensions");
    }
}

#[test]
fn names_prefixes_and_extensions_are_unique() {
    let mut names = HashSet::new();
    let mut prefixes = HashSet::new();
    let mut extensions = HashSet::new();

    for language in &LANGUAGES {
        assert!(
            names.insert(language.name),
            "{}: name repeated",
            language.name
        );
        assert!(
            prefixes.insert(language.prefix),
            "{}: prefix repeated",
            language.name
        );
        for ext in language.extensions {
            assert!(
                extensions.insert(*ext),
                "{}: .{ext} repeated",
                language.name
            );
        }
    }
}

#[test]
fn each_extension_finds_its_language() {
    for language in &LANGUAGES {
        for ext in language.extensions {
            let found = for_path(Path::new(&format!("file.{ext}")));

            assert_eq!(found.map(|l| l.name), Some(language.name), ".{ext}");
        }
    }
}

#[test]
fn every_rule_id_starts_with_the_prefix_of_its_language() {
    for language in &LANGUAGES {
        let ids = language
            .rules
            .lines()
            .filter_map(|l| l.strip_prefix("id: "));

        for id in ids {
            assert!(
                id.starts_with(&format!("{}-", language.prefix)),
                "{}: rule `{id}`",
                language.name
            );
        }
    }
}
