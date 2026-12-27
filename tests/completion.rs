use clang::*;
use clang::completion::*;

pub fn test(clang: &Clang) {
    // CompletionString __________________________

    let source = "
        struct A {
            /// \\brief An integer field.
            int a;
            int b;
            int c;
        };
        void b() { A a; a. }
    ";

    super::with_temporary_file("test.cpp", source, |_, f| {
        let index = Index::new(&clang, false, false);
        let tu = index.parser(f).briefs_in_completion_results(true).parse().unwrap();

        let results = tu.completer(f, 8, 27).briefs(true).complete();
        assert_eq!(results.get_container_kind(), Some((EntityKind::StructDecl, false)));
        assert!(results.get_diagnostics(&tu).is_empty());
        assert_eq!(results.get_usr(), Some(Usr("c:@S@A".into())));

        let context = results.get_context().unwrap();
        assert!(!context.all_types);
        assert!(!context.all_values);
        assert!(!context.class_type_values);
        assert!(context.dot_members);
        assert!(!context.arrow_members);
        assert!(!context.enum_tags);
        assert!(!context.union_tags);
        assert!(!context.struct_tags);
        assert!(!context.class_names);
        assert!(!context.namespaces);
        assert!(!context.nested_name_specifiers);
        assert!(!context.macro_names);
        assert!(!context.natural_language);
        assert!(!context.objc_object_values);
        assert!(!context.objc_selector_values);
        assert!(!context.objc_property_members);
        assert!(!context.objc_interfaces);
        assert!(!context.objc_protocols);
        assert!(!context.objc_categories);
        assert!(!context.objc_instance_messages);
        assert!(!context.objc_class_messages);
        assert!(!context.objc_selector_names);

        if cfg!(feature="clang_6_0") {
            // Newer libclang versions add implicit members, so check the declared members by
            // content instead of by position.
            test_member_results(&results);
            return;
        }

        let mut results = results.get_results();
        if cfg!(target_os="windows") && cfg!(feature="clang_3_8") {
            assert_eq!(results.len(), 7);
        } else {
            assert_eq!(results.len(), 6);
        }
        results.sort();

        macro_rules! assert_result_eq {
            ($result:expr, $kind:expr, $priority:expr, $brief:expr, $parent:expr, $typed:expr, $chunks:expr) => ({
                let result = $result;
                assert_eq!(result.kind, $kind);
                assert_eq!(result.string.get_priority(), $priority);
                assert_eq!(result.string.get_annotations().len(), 0);
                assert_eq!(result.string.get_availability(), Availability::Available);
                assert_eq!(result.string.get_comment_brief(), $brief);
                assert_eq!(result.string.get_parent_name(), Some($parent.into()));
                assert_eq!(result.string.get_typed_text(), Some($typed.into()));
                assert_eq!(result.string.get_chunks(), $chunks);
            });
        }

        assert_result_eq!(results[0], EntityKind::Method, 34, None, "A", "operator=", &[
            CompletionChunk::ResultType("A &".into()),
            CompletionChunk::TypedText("operator=".into()),
            CompletionChunk::LeftParenthesis,
            CompletionChunk::Placeholder("const A &".into()),
            CompletionChunk::RightParenthesis,
        ]);

        let offset = if cfg!(target_os="windows") && cfg!(feature="clang_3_8") {
            assert_result_eq!(results[1], EntityKind::Method, 34, None, "A", "operator=", &[
                CompletionChunk::ResultType("A &".into()),
                CompletionChunk::TypedText("operator=".into()),
                CompletionChunk::LeftParenthesis,
                CompletionChunk::Placeholder("A &&".into()),
                CompletionChunk::RightParenthesis,
            ]);
            1
        } else {
            0
        };

        assert_result_eq!(results[1 + offset], EntityKind::Destructor, 34, None, "A", "~A", &[
            CompletionChunk::ResultType("void".into()),
            CompletionChunk::TypedText("~A".into()),
            CompletionChunk::LeftParenthesis,
            CompletionChunk::RightParenthesis,
        ]);

        let brief = Some("An integer field.".into());
        assert_result_eq!(results[2 + offset], EntityKind::FieldDecl, 35, brief, "A", "a", &[
            CompletionChunk::ResultType("int".into()),
            CompletionChunk::TypedText("a".into()),
        ]);

        assert_result_eq!(results[3 + offset], EntityKind::FieldDecl, 35, None, "A", "b", &[
            CompletionChunk::ResultType("int".into()),
            CompletionChunk::TypedText("b".into()),
        ]);

        assert_result_eq!(results[4 + offset], EntityKind::FieldDecl, 35, None, "A", "c", &[
            CompletionChunk::ResultType("int".into()),
            CompletionChunk::TypedText("c".into()),
        ]);

        assert_result_eq!(results[5 + offset], EntityKind::StructDecl, 75, None, "A", "A", &[
            CompletionChunk::TypedText("A".into()),
            CompletionChunk::Text("::".into()),
        ]);
    });
}

/// Checks the results of completing `a.` for the struct `A` declared in `test` by content.
fn test_member_results(results: &CompletionResults) {
    let mut members = results.get_results();
    members.sort();

    // The results are sorted by priority and then by typed text.
    for pair in members.windows(2) {
        let (first, second) = (&pair[0].string, &pair[1].string);
        assert!(first.get_priority() <= second.get_priority(), "{:?} > {:?}", first, second);
        if first.get_priority() == second.get_priority() {
            assert!(first.get_typed_text() <= second.get_typed_text());
        }
        assert_ne!(pair[0].cmp(&pair[1]), std::cmp::Ordering::Greater);
    }

    let field = |name: &str| members.iter().find(|r| {
        r.kind == EntityKind::FieldDecl && r.string.get_typed_text().as_deref() == Some(name)
    }).unwrap_or_else(|| panic!("no completion result for field {:?} in {:?}", name, results));

    let brief = Some("An integer field.".to_string());
    for (name, expected_brief) in [("a", brief), ("b", None), ("c", None)] {
        let result = field(name);
        assert_eq!(result.string.get_parent_name(), Some("A".into()));
        assert_eq!(result.string.get_availability(), Availability::Available);
        assert!(result.string.get_annotations().is_empty());
        assert_eq!(result.string.get_comment_brief(), expected_brief);
        assert_eq!(result.string.get_chunks(), &[
            CompletionChunk::ResultType("int".into()),
            CompletionChunk::TypedText(name.into()),
        ]);
        // A completion string equals itself and orders the same as an identical one.
        assert_eq!(result.string, result.string);
        assert_eq!(result.cmp(result), std::cmp::Ordering::Equal);
        let debug = format!("{:?}", result.string);
        assert!(debug.contains(&format!("TypedText({:?})", name)), "{}", debug);
    }

    // Fields of the same struct share one priority and sort by name.
    let priorities = ["a", "b", "c"].map(|n| field(n).string.get_priority());
    assert!(priorities.iter().all(|&p| p == priorities[0]));

    let destructor = members.iter().find(|r| r.kind == EntityKind::Destructor).unwrap();
    assert_eq!(destructor.string.get_typed_text(), Some("~A".into()));
    assert_eq!(destructor.string.get_chunks(), &[
        CompletionChunk::ResultType("void".into()),
        CompletionChunk::TypedText("~A".into()),
        CompletionChunk::LeftParenthesis,
        CompletionChunk::RightParenthesis,
    ]);
    assert!(members.iter().any(|r| r.kind == EntityKind::Method
        && r.string.get_typed_text().as_deref() == Some("operator=")));

    let debug = format!("{:?}", results);
    assert!(debug.starts_with("CompletionResults"), "{}", debug);
    assert!(debug.contains("FieldDecl"), "{}", debug);
}

pub fn test_overload(clang: &Clang) {
    // A call with a defaulted parameter yields an overload candidate whose optional chunk holds
    // the defaulted parameter.

    let source = "
        int f(int x, int y = 0);
        void g() { f( }
    ";

    super::with_temporary_file("test.cpp", source, |_, f| {
        let index = Index::new(&clang, false, false);
        let tu = index.parser(f).parse().unwrap();
        let results = tu.completer(f, 3, 22).complete();
        assert_eq!(results.get_objc_selector(), None);
        let context = results.get_context().unwrap();
        assert!(context.all_values);
        assert!(!context.dot_members);

        let results = results.get_results();
        let candidate = results.iter().find(|r| r.kind == EntityKind::OverloadCandidate)
            .unwrap_or_else(|| panic!("no overload candidate in {:?}", results));
        let chunks = candidate.string.get_chunks();
        // The candidate names the function in a text chunk, as nothing is typed yet.
        assert_eq!(candidate.string.get_typed_text(), None);
        assert_eq!(chunks[0], CompletionChunk::ResultType("int".into()));
        assert_eq!(chunks[1], CompletionChunk::Text("f".into()));
        assert_eq!(chunks[2], CompletionChunk::LeftParenthesis);
        assert_eq!(chunks[3], CompletionChunk::CurrentParameter("int x".into()));
        assert_eq!(chunks[5], CompletionChunk::RightParenthesis);
        assert_eq!(chunks.len(), 6);

        let texts = chunks.iter().map(|c| c.get_text()).collect::<Vec<_>>();
        assert_eq!(texts, &[
            Some("int".to_string()), Some("f".into()), Some("(".into()), Some("int x".into()), None,
            Some(")".into()),
        ]);
        assert_eq!(chunks.iter().filter(|c| c.is_optional()).count(), 1);

        match chunks[4] {
            CompletionChunk::Optional(ref optional) => {
                assert_eq!(optional.get_chunks(), &[
                    CompletionChunk::Comma,
                    CompletionChunk::Placeholder("int y = 0".into()),
                ]);
                assert_eq!(optional.get_typed_text(), None);
            },
            ref other => panic!("expected an optional chunk, got {:?}", other),
        }

        let function = results.iter().find(|r| {
            r.kind == EntityKind::FunctionDecl && r.string.get_typed_text().as_deref() == Some("f")
        }).unwrap_or_else(|| panic!("no completion result for f in {:?}", results));
        assert!(function.string.get_chunks().iter().any(|c| c.is_optional()));
        assert!(function.string.get_chunks().contains(&CompletionChunk::Placeholder("int x".into())));
    });
}

pub fn test_unsaved(clang: &Clang) {
    // Completion reads the unsaved contents of a file instead of the contents on disk.

    let source = "struct A { int a; }; void b() { A a; a. }";

    super::with_temporary_file("test.cpp", source, |_, f| {
        let index = Index::new(&clang, false, false);
        let tu = index.parser(f).parse().unwrap();

        let fields = |results: &CompletionResults| {
            let mut names = results.get_results().iter()
                .filter(|r| r.kind == EntityKind::FieldDecl)
                .filter_map(|r| r.string.get_typed_text())
                .collect::<Vec<_>>();
            names.sort();
            names
        };

        assert_eq!(fields(&tu.completer(f, 1, 40).complete()), &["a"]);

        let unsaved = Unsaved::new(f, "struct A { int y; int z; }; void b() { A a; a. }");
        let results = tu.completer(f, 1, 47).unsaved(&[unsaved]).complete();
        assert_eq!(fields(&results), &["y", "z"]);
        assert_eq!(results.get_container_kind(), Some((EntityKind::StructDecl, false)));
    });
}

pub fn test_chunk_text() {
    // Every chunk but an optional one has text; punctuation chunks have their punctuation.

    let cases = [
        (CompletionChunk::Colon, ":"),
        (CompletionChunk::Comma, ","),
        (CompletionChunk::Equals, "="),
        (CompletionChunk::Semicolon, ";"),
        (CompletionChunk::LeftAngleBracket, "<"),
        (CompletionChunk::RightAngleBracket, ">"),
        (CompletionChunk::LeftBrace, "{"),
        (CompletionChunk::RightBrace, "}"),
        (CompletionChunk::LeftParenthesis, "("),
        (CompletionChunk::RightParenthesis, ")"),
        (CompletionChunk::LeftSquareBracket, "["),
        (CompletionChunk::RightSquareBracket, "]"),
        (CompletionChunk::CurrentParameter("int x".into()), "int x"),
        (CompletionChunk::Informative("const".into()), "const"),
        (CompletionChunk::Placeholder("expression".into()), "expression"),
        (CompletionChunk::ResultType("int".into()), "int"),
        (CompletionChunk::TypedText("f".into()), "f"),
        (CompletionChunk::Text("::".into()), "::"),
        (CompletionChunk::HorizontalSpace(" ".into()), " "),
        (CompletionChunk::VerticalSpace("\n".into()), "\n"),
    ];

    for (chunk, text) in &cases {
        assert_eq!(chunk.get_text().as_deref(), Some(*text), "{:?}", chunk);
        assert!(!chunk.is_optional(), "{:?}", chunk);
    }
}
