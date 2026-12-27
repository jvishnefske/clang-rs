use clang::*;
use clang::diagnostic::*;

pub fn test(clang: &Clang) {
    let source = "
        int add(float a, float b) { return a + b; }
        template <typename T> void f() { T::U dependent; }
        struct Integer { int i; }; Integer i = { i: 0 };
    ";

    // Windows targets default to Microsoft compatibility, which delays parsing template bodies and
    // accepts a missing `typename`.
    let arguments = &["-Wconversion", "-fno-delayed-template-parsing", "-fno-ms-compatibility"];
    super::with_translation_unit(&clang, "test.cpp", source, arguments, |_, f, tu| {
        let file = tu.get_file(f).unwrap();

        let diagnostics = tu.get_diagnostics();
        assert_eq!(diagnostics.len(), 3);

        macro_rules! assert_diagnostic_eq {
            ($diagnostic:expr, $severity:expr, $text:expr, $location:expr, $ranges:expr, $fix_its:expr) => ({
                let diagnostic = $diagnostic;
                assert_eq!(diagnostic.get_severity(), $severity);
                assert_eq!(diagnostic.get_text(), $text);
                assert_eq!(diagnostic.get_location(), $location);
                assert_eq!(diagnostic.get_ranges(), $ranges);
                assert_eq!(diagnostic.get_fix_its(), $fix_its);
                assert!(diagnostic.get_children().is_empty());
                let actual = diagnostic.formatter().source_location(false).option(false).format();
                let expected = match $severity {
                    Severity::Warning => format!("warning: {}", $text),
                    Severity::Error => format!("error: {}", $text),
                    _ => unreachable!(),
                };
                assert_eq!(actual, expected);
            });
        }

        let text = "implicit conversion turns floating-point number into integer: 'float' to 'int'";
        assert_diagnostic_eq!(diagnostics[0], Severity::Warning, text, file.get_location(2, 46), &[
            range!(file, 2, 44, 2, 49),
            range!(file, 2, 37, 2, 43),
        ], &[
        ]);

        let text = "missing 'typename' prior to dependent type name 'T::U'";
        assert_diagnostic_eq!(diagnostics[1], Severity::Error, text, file.get_location(3, 42), &[
            range!(file, 3, 42, 3, 46)
        ], &[
            FixIt::Insertion(file.get_location(3, 42), "typename ".into())
        ]);

        let text = "use of GNU old-style field designator extension";
        assert_diagnostic_eq!(diagnostics[2], Severity::Warning, text, file.get_location(4, 50), &[
        ], &[
            FixIt::Replacement(range!(file, 4, 50, 4, 52), ".i = ".into())
        ]);
    });
}

pub fn test_children_and_deletions(clang: &Clang) {
    // An overload resolution error carries one note per candidate, and a stray semicolon has a
    // fix-it that deletes it.

    let source = "
        void f(int, int); void f(double, double);
        void g() { f(\"x\"); }
        int x;;
    ";

    let arguments = &["-Wextra-semi", "-std=c++17"];
    super::with_translation_unit(&clang, "test.cpp", source, arguments, |_, f, tu| {
        let file = tu.get_file(f).unwrap();

        let diagnostics = tu.get_diagnostics();
        assert_eq!(diagnostics.len(), 2, "{:?}", diagnostics);
        let (error, warning) = (diagnostics[0], diagnostics[1]);

        assert_eq!(error.get_severity(), Severity::Error);
        assert_eq!(error.get_text(), "no matching function for call to 'f'");
        assert_eq!(error.get_location(), file.get_location(3, 20));
        assert!(error.get_fix_its().is_empty());

        let children = error.get_children();
        assert_eq!(children.len(), 2, "{:?}", children);
        let mut locations = children.iter().map(|c| {
            assert_eq!(c.get_severity(), Severity::Note);
            assert!(c.get_text().starts_with("candidate function not viable"), "{}", c.get_text());
            assert!(c.get_children().is_empty());
            c.get_location().get_file_location()
        }).map(|l| (l.line, l.column)).collect::<Vec<_>>();
        locations.sort();
        assert_eq!(locations, &[(2, 14), (2, 32)]);

        assert_eq!(warning.get_severity(), Severity::Warning);
        assert_eq!(warning.get_location(), file.get_location(4, 15));
        assert_eq!(warning.get_fix_its(), &[FixIt::Deletion(range!(file, 4, 15, 4, 16))]);

        // Diagnostics compare by identity and order by severity.
        assert_eq!(error, error);
        assert_ne!(error, warning);
        assert!(warning < error);
        assert!(children[0] < warning);

        // Display uses the default diagnostic format, which leads with the source location.
        let displayed = error.to_string();
        let name = f.file_name().unwrap().to_str().unwrap();
        assert!(displayed.contains(name), "{}", displayed);
        assert!(displayed.contains(":3:20: error: no matching function for call to 'f'"), "{}", displayed);
        assert_eq!(displayed, error.formatter().format());

        let debug = format!("{:?}", warning);
        assert!(debug.starts_with("Diagnostic {"), "{}", debug);
        assert!(debug.contains("severity: Warning"), "{}", debug);
    });
}
