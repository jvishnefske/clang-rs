//! Parses an arbitrary C header and runs every `clang::sonar` finder over it.
//!
//! Oracles: no panic or undefined behaviour, each finder yields a name at most once (as its
//! documentation promises), and every simple definition's value comes from a number literal.
#![no_main]
#![forbid(unsafe_code)]

use std::collections::HashSet;

use clang::sonar;
use clang::token::TokenKind;
use clang::{Clang, Index, Unsaved};
use libfuzzer_sys::fuzz_target;

fn assert_unique<'a, I: Iterator<Item = &'a str>>(names: I) {
    let mut seen = HashSet::new();
    for name in names {
        assert!(seen.insert(name.to_owned()), "{name} reported twice");
    }
}

fuzz_target!(|data: &[u8]| {
    let Ok(source) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(clang) = Clang::new() else {
        return;
    };
    let index = Index::new(&clang, false, false);
    let path = "fuzz.h";
    let unsaved = [Unsaved::new(path, source)];
    let Ok(tu) = index
        .parser(path)
        .arguments(&["-x", "c"])
        .unsaved(&unsaved)
        .detailed_preprocessing_record(true)
        .parse()
    else {
        return;
    };
    let children = tu.get_entity().get_children();

    let definitions = sonar::find_definitions(children.clone()).collect::<Vec<_>>();
    assert_unique(definitions.iter().map(|d| d.name.as_str()));
    for definition in &definitions {
        let tokens = definition
            .entity
            .get_range()
            .map(|r| r.tokenize())
            .unwrap_or_default();
        let value = tokens.iter().skip(1).find(|t| t.get_spelling() != "-");
        assert_eq!(
            value.map(|t| t.get_kind()),
            Some(TokenKind::Literal),
            "{definition:?}"
        );
    }

    let enums = sonar::find_enums(children.clone()).collect::<Vec<_>>();
    assert_unique(enums.iter().map(|d| d.name.as_str()));
    let functions = sonar::find_functions(children.clone()).collect::<Vec<_>>();
    assert_unique(functions.iter().map(|d| d.name.as_str()));
    let structs = sonar::find_structs(children.clone()).collect::<Vec<_>>();
    assert_unique(structs.iter().map(|d| d.name.as_str()));
    let typedefs = sonar::find_typedefs(children.clone()).collect::<Vec<_>>();
    assert_unique(typedefs.iter().map(|d| d.name.as_str()));
    let unions = sonar::find_unions(children).collect::<Vec<_>>();
    assert_unique(unions.iter().map(|d| d.name.as_str()));
});
