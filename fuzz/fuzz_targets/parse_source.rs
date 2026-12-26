//! Parses arbitrary C++ source with libclang and walks everything the wrapper exposes for it.
//!
//! Oracles: no panic or undefined behaviour in the wrapper, every token's spelling is the source
//! text at the token's offset, and formatting each diagnostic succeeds.
#![no_main]
#![forbid(unsafe_code)]

use clang::{Clang, Entity, Index, TranslationUnit, Unsaved};
use libfuzzer_sys::fuzz_target;

/// The most entities visited per input, so deep or wide ASTs stay fast.
const MAX_ENTITIES: usize = 4096;

fn visit_type(type_: clang::Type) {
    let _ = type_.get_display_name();
    let _ = type_.get_kind();
    let _ = type_.get_sizeof();
    let _ = type_.get_alignof();
    let _ = type_.get_canonical_type().get_display_name();
    let _ = type_.get_pointee_type().map(|t| t.get_display_name());
    let _ = type_.get_element_type().map(|t| t.get_display_name());
    let _ = type_.get_argument_types();
    let _ = type_.get_result_type().map(|t| t.get_display_name());
    let _ = type_.get_fields();
    let _ = type_.get_declaration().map(|d| d.get_name());
    let _ = type_.get_elaborated_type().map(|t| t.get_display_name());
    let _ = type_.is_elaborated();
    let _ = type_.is_pod();
}

fn visit_entity(entity: Entity, budget: &mut usize) {
    if *budget == 0 {
        return;
    }
    *budget -= 1;

    let _ = entity.get_kind();
    let _ = entity.get_name();
    let _ = entity.get_display_name();
    let _ = entity.get_usr();
    let _ = entity.get_location().map(|l| l.get_file_location());
    let _ = entity.get_range().map(|r| (r.get_start(), r.get_end()));
    let _ = entity.get_name_ranges();
    let _ = entity.get_comment();
    let _ = entity.get_comment_brief();
    let _ = entity.get_arguments();
    let _ = entity.get_template_arguments();
    let _ = entity.get_overridden_methods();
    let _ = entity.get_overloaded_declarations();
    let _ = entity.get_enum_constant_value();
    let _ = entity.get_storage_class();
    let _ = entity.get_linkage();
    let _ = entity.get_availability();
    let _ = entity.get_platform_availability();
    let _ = entity.get_reference().map(|r| r.get_kind());
    let _ = entity.get_definition().map(|d| d.get_kind());
    let _ = entity.get_semantic_parent().map(|p| p.get_kind());
    let _ = entity.is_anonymous();
    let _ = entity.is_definition();
    let _ = entity.is_in_main_file();
    let _ = entity.evaluate();
    if let Some(type_) = entity.get_type() {
        visit_type(type_);
    }
    if let Some(type_) = entity.get_typedef_underlying_type() {
        visit_type(type_);
    }
    if let Some(type_) = entity.get_result_type() {
        visit_type(type_);
    }

    for child in entity.get_children() {
        visit_entity(child, budget);
    }
}

fn check_tokens(tu: &TranslationUnit, source: &str) {
    let Some(range) = tu.get_entity().get_range() else {
        return;
    };
    for token in range.tokenize() {
        let spelling = token.get_spelling();
        let location = token.get_range().get_start().get_file_location();
        if location.file.is_none() {
            continue;
        }
        let start = location.offset as usize;
        // libclang spells a token from the source text; the wrapper must not change it.
        assert_eq!(
            source.get(start..start + spelling.len()),
            Some(spelling.as_str())
        );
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
    let path = "fuzz.cpp";
    let unsaved = [Unsaved::new(path, source)];
    let Ok(tu) = index
        .parser(path)
        .arguments(&["-std=c++17"])
        .unsaved(&unsaved)
        .detailed_preprocessing_record(true)
        .parse()
    else {
        return;
    };

    for diagnostic in tu.get_diagnostics() {
        let _ = diagnostic.get_severity();
        let _ = diagnostic.get_ranges();
        let _ = diagnostic.get_fix_its();
        let _ = diagnostic.formatter().format();
    }

    let mut budget = MAX_ENTITIES;
    visit_entity(tu.get_entity(), &mut budget);
    if let Some(file) = tu.get_file(path) {
        let _ = file.get_skipped_ranges();
        let _ = file.is_include_guarded();
    }
    let _ = tu.get_skipped_ranges();
    let _ = tu.get_memory_usage();
    check_tokens(&tu, source);
});
