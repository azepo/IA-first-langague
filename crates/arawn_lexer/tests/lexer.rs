use arawn_diag::codes;
use arawn_lexer::{lex, Lexed, TokenKind, TokenKind::*};

/// Jetons significatifs (sans trivia ni Eof), avec leur texte.
fn significant(src: &str) -> Vec<(TokenKind, &str)> {
    lex(src)
        .tokens
        .iter()
        .filter(|t| !t.kind.is_trivia() && t.kind != Eof)
        .map(|t| (t.kind, &src[t.span.range()]))
        .collect()
}

fn kinds(src: &str) -> Vec<TokenKind> {
    significant(src).into_iter().map(|(k, _)| k).collect()
}

fn codes_of(lexed: &Lexed) -> Vec<&'static str> {
    lexed.diagnostics.iter().map(|d| d.code).collect()
}

/// Applique le premier correctif du premier diagnostic.
fn apply_first_fix(src: &str) -> String {
    let lexed = lex(src);
    let fix = &lexed.diagnostics[0].fixes[0];
    let mut out = src.to_string();
    out.replace_range(fix.span.range(), &fix.replacement);
    out
}

fn assert_lossless(src: &str) {
    let lexed = lex(src);
    let mut rebuilt = String::new();
    let mut expected_start = 0;
    for t in &lexed.tokens {
        assert_eq!(t.span.start as usize, expected_start, "jetons non contigus");
        rebuilt.push_str(&src[t.span.range()]);
        expected_start = t.span.end as usize;
    }
    assert_eq!(rebuilt, src);
    assert_eq!(lexed.tokens.last().unwrap().kind, Eof);
}

// ---------- Cas valides ----------

#[test]
fn reference_example_has_no_errors_and_is_lossless() {
    let src = include_str!("../../../exemples/banque.ara");
    let lexed = lex(src);
    assert!(lexed.diagnostics.is_empty(), "{:#?}", lexed.diagnostics);
    assert_lossless(src);
}

#[test]
fn function_header() {
    assert_eq!(
        kinds("fn transfer\n  param from: edit Account\n"),
        vec![KwFn, Ident, Newline, KwParam, Ident, Colon, KwEdit, UpperIdent, Newline]
    );
}

#[test]
fn contextual_words_are_identifiers() {
    for word in ["from", "allowed", "rust", "copy", "result", "old"] {
        assert_eq!(kinds(word), vec![Ident], "{word}");
    }
}

#[test]
fn scenario_block() {
    assert_eq!(
        kinds("scenario \"VIR-001\"\n  step \"Soit un compte A\"\nend scenario \"VIR-001\"\n"),
        vec![KwScenario, Text, Newline, KwStep, Text, Newline, KwEnd, KwScenario, Text, Newline]
    );
}

#[test]
fn self_keywords() {
    assert_eq!(kinds("self Self"), vec![KwSelf, KwSelfType]);
}

#[test]
fn upper_identifiers() {
    assert_eq!(kinds("Account U64 MAX_SIZE T"), vec![UpperIdent; 4]);
    assert!(lex("Account U64 MAX_SIZE T").diagnostics.is_empty());
}

#[test]
fn operators() {
    assert_eq!(
        kinds("a == b != c <= d >= e < f > g + - * / % = & _"),
        vec![
            Ident, EqEq, Ident, NotEq, Ident, Le, Ident, Ge, Ident, Lt, Ident, Gt, Ident, Plus,
            Minus, Star, Slash, Percent, Eq, Amp, Underscore
        ]
    );
}

#[test]
fn delimiters() {
    assert_eq!(
        kinds("f(a: [1, 2]) .{X}"),
        vec![
            Ident, LParen, Ident, Colon, LBracket, Int, Comma, Int, RBracket, RParen, Dot, LBrace,
            UpperIdent, RBrace
        ]
    );
}

#[test]
fn newlines_and_crlf() {
    let src = "let a = 1\r\nlet b = 2\n";
    assert_eq!(
        kinds(src),
        vec![KwLet, Ident, Eq, Int, Newline, KwLet, Ident, Eq, Int, Newline]
    );
    assert_lossless(src);
}

#[test]
fn comments_are_trivia() {
    let lexed = lex("let a = 1 -- commentaire é\n");
    assert!(lexed.diagnostics.is_empty());
    assert!(lexed.tokens.iter().any(|t| t.kind == Comment));
    assert_eq!(
        kinds("let a = 1 -- x\n"),
        vec![KwLet, Ident, Eq, Int, Newline]
    );
}

#[test]
fn numbers() {
    assert_eq!(
        significant("42 1_000 0xFF 0b1010 3.14 1.5e10 2.0E-3"),
        vec![
            (Int, "42"),
            (Int, "1_000"),
            (Int, "0xFF"),
            (Int, "0b1010"),
            (Float, "3.14"),
            (Float, "1.5e10"),
            (Float, "2.0E-3")
        ]
    );
    assert!(lex("42 1_000 0xFF 0b1010 3.14 1.5e10")
        .diagnostics
        .is_empty());
}

#[test]
fn method_call_on_integer() {
    assert_eq!(kinds("1.to_text()"), vec![Int, Dot, Ident, LParen, RParen]);
}

#[test]
fn strings_with_escapes_and_unicode() {
    let src = r#""ligne\n\t\"é€\" \u{1F600} \\""#;
    let lexed = lex(src);
    assert!(lexed.diagnostics.is_empty(), "{:#?}", lexed.diagnostics);
    assert_eq!(kinds(src), vec![Text]);
}

// ---------- Erreurs et correctifs ----------

#[test]
fn unterminated_string() {
    let lexed = lex("let s = \"abc\nlet t = 1\n");
    assert_eq!(codes_of(&lexed), vec![codes::UNTERMINATED_TEXT]);
    assert_eq!(apply_first_fix("let s = \"abc\n"), "let s = \"abc\"\n");
    // La ligne suivante est intacte.
    assert_eq!(
        kinds("let s = \"abc\nlet t = 1"),
        vec![KwLet, Ident, Eq, Text, Newline, KwLet, Ident, Eq, Int]
    );
}

#[test]
fn invalid_escapes() {
    assert_eq!(codes_of(&lex(r#""\q""#)), vec![codes::INVALID_ESCAPE]);
    assert_eq!(apply_first_fix(r#""c:\d""#), r#""c:\\d""#);
    assert_eq!(
        codes_of(&lex(r#""\u{110000}""#)),
        vec![codes::INVALID_ESCAPE]
    );
    assert_eq!(codes_of(&lex(r#""\u{}""#)), vec![codes::INVALID_ESCAPE]);
    assert_eq!(codes_of(&lex(r#""\u0041""#)), vec![codes::INVALID_ESCAPE]);
}

#[test]
fn non_ascii_identifier() {
    let lexed = lex("let durée = 3");
    assert_eq!(codes_of(&lexed), vec![codes::NON_ASCII_IDENT]);
    assert_eq!(kinds("let durée = 3"), vec![KwLet, Ident, Eq, Int]);
}

#[test]
fn wrong_case_with_fixes() {
    assert_eq!(apply_first_fix("let accountId = 1"), "let account_id = 1");
    assert_eq!(
        apply_first_fix("type My_type = record"),
        "type MyType = record"
    );
    assert_eq!(
        apply_first_fix("const MAX__SIZE_ = 1"),
        "const MAX_SIZE = 1"
    );
    assert_eq!(apply_first_fix("let _tmp = 1"), "let tmp = 1");
    assert_eq!(codes_of(&lex("let a__b = 1")), vec![codes::WRONG_CASE]);
}

#[test]
fn number_errors() {
    assert_eq!(codes_of(&lex("10u32")), vec![codes::NUMBER_SUFFIX]);
    assert_eq!(apply_first_fix("let x = 10u32"), "let x = 10");
    assert_eq!(apply_first_fix("1__000_"), "1000");
    assert_eq!(codes_of(&lex("0x_FF")), vec![codes::MALFORMED_NUMBER]);
    assert_eq!(codes_of(&lex("0x")), vec![codes::MALFORMED_NUMBER]);
    assert_eq!(kinds("10u32"), vec![Int]);
}

#[test]
fn foreign_syntax_is_explained_and_fixed() {
    assert_eq!(apply_first_fix("a && b"), "a and b");
    assert_eq!(apply_first_fix("a || b"), "a or b");
    assert_eq!(apply_first_fix("!ready"), "not ready");
    assert_eq!(apply_first_fix("let a = 1;"), "let a = 1");
    assert_eq!(apply_first_fix("// note"), "-- note");
    assert_eq!(apply_first_fix("# note"), "-- note");
    assert_eq!(apply_first_fix("Account::new"), "Account.new");
    assert_eq!(apply_first_fix("case x => y"), "case x then y");
    for src in ["x?", "fn f() -> I64", "x += 1", "'a", "/* c */", "a | b"] {
        let lexed = lex(src);
        assert!(
            codes_of(&lexed).contains(&codes::FOREIGN_SYNTAX),
            "{src} : {:#?}",
            lexed.diagnostics
        );
    }
}

#[test]
fn unexpected_characters() {
    assert_eq!(codes_of(&lex("a $ b")), vec![codes::UNEXPECTED_CHAR]);
    assert_eq!(codes_of(&lex("a → b")), vec![codes::UNEXPECTED_CHAR]);
    assert_eq!(kinds("a $ b"), vec![Ident, Error, Ident]);
}

#[test]
fn lossless_even_with_errors() {
    assert_lossless("let durée = 10u32 && \"abc\n# x\r\n→ $ 'a \u{0} 0x_ \"\\q\" ");
    assert_lossless("");
}

#[test]
fn keyword_ranges() {
    assert!(KwModule.is_keyword());
    assert!(KwTodo.is_keyword());
    assert!(!Ident.is_keyword());
    assert!(!LParen.is_keyword());
}
