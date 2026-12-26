//! Shared setup for the fuzz targets: parse fuzz input as an unsaved file with libclang.

use clang::{Clang, Index, TranslationUnit, Unsaved};

/// Parses `data`, if it is UTF-8, as the unsaved file `path` with `arguments`, and calls `f`
/// with the source text and the translation unit.
pub fn with_translation_unit<F>(data: &[u8], path: &str, arguments: &[&str], f: F)
where
    F: FnOnce(&str, &TranslationUnit),
{
    let Ok(source) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(clang) = Clang::new() else {
        return;
    };
    let index = Index::new(&clang, false, false);
    let unsaved = [Unsaved::new(path, source)];
    let Ok(tu) = index
        .parser(path)
        .arguments(arguments)
        .unsaved(&unsaved)
        .detailed_preprocessing_record(true)
        .parse()
    else {
        return;
    };
    f(source, &tu);
}
