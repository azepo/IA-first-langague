use arawn_diag::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

/// Genre d'un jeton. Le lexer est sans perte : la concaténation des textes de
/// tous les jetons redonne exactement le fichier source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    // --- Trivia (ignorés par le parser, gardés pour le formateur) ---
    Whitespace,
    Comment,
    /// Fin d'instruction. Le parser l'ignore à l'intérieur de ( ) [ ] { }.
    Newline,

    // --- Noms et littéraux ---
    /// snake_case : variables, fonctions, champs, modules.
    Ident,
    /// PascalCase (types, variantes) ou UPPER_SNAKE (constantes).
    /// La distinction se fait au parser, selon le contexte.
    UpperIdent,
    Int,
    Float,
    Text,

    // --- Mots-clés réservés ---
    KwModule,
    KwIntent,
    KwExports,
    KwImport,
    KwEffects,
    KwConst,
    KwType,
    KwRecord,
    KwChoice,
    KwInvariant,
    KwEnd,
    KwFn,
    KwParam,
    KwReturns,
    KwRequires,
    KwEnsures,
    KwDo,
    KwOwn,
    KwView,
    KwEdit,
    KwMove,
    KwSelf,
    /// `Self`
    KwSelfType,
    KwInterface,
    KwImplement,
    KwFor,
    KwExtern,
    KwExample,
    KwTest,
    KwProperty,
    KwForAll,
    KwWhere,
    KwLet,
    KwVar,
    KwSet,
    KwIf,
    KwThen,
    KwElif,
    KwElse,
    KwMatch,
    KwCase,
    KwIn,
    KwWhile,
    KwLoop,
    KwScope,
    KwSpawn,
    KwReturn,
    KwYield,
    KwBreak,
    KwContinue,
    KwAssert,
    KwAnd,
    KwOr,
    KwNot,
    KwImplies,
    KwTry,
    KwTrue,
    KwFalse,
    KwOk,
    KwErr,
    KwSome,
    KwNone,
    KwUnit,
    KwScenario,
    KwStep,
    /// Doit rester le dernier mot-clé (voir `is_keyword`).
    KwTodo,

    // --- Ponctuation ---
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Dot,
    Colon,
    Eq,
    EqEq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Amp,
    Underscore,

    // --- Spéciaux ---
    /// Texte non reconnu ; un diagnostic l'accompagne toujours.
    Error,
    Eof,
}

impl TokenKind {
    pub fn is_trivia(self) -> bool {
        matches!(self, TokenKind::Whitespace | TokenKind::Comment)
    }

    pub fn is_keyword(self) -> bool {
        let k = self as u16;
        k >= TokenKind::KwModule as u16 && k <= TokenKind::KwTodo as u16
    }

    /// Mot-clé réservé correspondant à `text`, s'il y en a un.
    ///
    /// Certains mots n'ont un sens que dans un contexte précis et restent des
    /// identifiants ordinaires : `allowed`, `rust`, `from`, `copy`, `result`, `old`.
    /// Le parser les reconnaît d'après leur texte.
    pub fn keyword(text: &str) -> Option<TokenKind> {
        use TokenKind::*;
        Some(match text {
            "module" => KwModule,
            "intent" => KwIntent,
            "exports" => KwExports,
            "import" => KwImport,
            "effects" => KwEffects,
            "const" => KwConst,
            "type" => KwType,
            "record" => KwRecord,
            "choice" => KwChoice,
            "invariant" => KwInvariant,
            "end" => KwEnd,
            "fn" => KwFn,
            "param" => KwParam,
            "returns" => KwReturns,
            "requires" => KwRequires,
            "ensures" => KwEnsures,
            "do" => KwDo,
            "own" => KwOwn,
            "view" => KwView,
            "edit" => KwEdit,
            "move" => KwMove,
            "self" => KwSelf,
            "interface" => KwInterface,
            "implement" => KwImplement,
            "for" => KwFor,
            "extern" => KwExtern,
            "example" => KwExample,
            "test" => KwTest,
            "property" => KwProperty,
            "for_all" => KwForAll,
            "where" => KwWhere,
            "let" => KwLet,
            "var" => KwVar,
            "set" => KwSet,
            "if" => KwIf,
            "then" => KwThen,
            "elif" => KwElif,
            "else" => KwElse,
            "match" => KwMatch,
            "case" => KwCase,
            "in" => KwIn,
            "while" => KwWhile,
            "loop" => KwLoop,
            "scope" => KwScope,
            "spawn" => KwSpawn,
            "return" => KwReturn,
            "yield" => KwYield,
            "break" => KwBreak,
            "continue" => KwContinue,
            "assert" => KwAssert,
            "and" => KwAnd,
            "or" => KwOr,
            "not" => KwNot,
            "implies" => KwImplies,
            "try" => KwTry,
            "true" => KwTrue,
            "false" => KwFalse,
            "ok" => KwOk,
            "err" => KwErr,
            "some" => KwSome,
            "none" => KwNone,
            "unit" => KwUnit,
            "scenario" => KwScenario,
            "step" => KwStep,
            "todo" => KwTodo,
            _ => return None,
        })
    }
}
