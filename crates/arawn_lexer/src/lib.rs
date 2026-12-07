//! Lexer d'Arawn.
//!
//! Propriétés garanties :
//! - **sans perte** : la concaténation des textes des jetons redonne la source ;
//! - **jamais bloquant** : une erreur produit un diagnostic et le lexer continue ;
//! - **diagnostics pour agents** : chaque erreur a un code stable et, si possible,
//!   un correctif applicable (casse, syntaxe d'un autre langage…).
//!
//! Le lexer ne suit pas l'imbrication des parenthèses : il émet `Newline` pour
//! chaque retour à la ligne, et c'est le parser qui les ignore entre ( ) [ ] { }.
//! Le parser, qui connaît la structure, peut ainsi mieux se rattraper.

mod casing;
mod token;

pub use token::{Token, TokenKind};

use arawn_diag::{codes, Diagnostic, Span};

/// Résultat du découpage en jetons. Le dernier jeton est toujours `Eof`.
#[derive(Debug)]
pub struct Lexed {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Lexed {
    pub fn has_errors(&self) -> bool {
        !self.diagnostics.is_empty()
    }
}

/// Découpe `source` en jetons.
pub fn lex(source: &str) -> Lexed {
    let mut lexer = Lexer {
        src: source,
        bytes: source.as_bytes(),
        pos: 0,
        tokens: Vec::new(),
        diagnostics: Vec::new(),
    };
    lexer.run();
    Lexed {
        tokens: lexer.tokens,
        diagnostics: lexer.diagnostics,
    }
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    /// Toujours sur une frontière de caractère UTF-8.
    pos: usize,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

impl Lexer<'_> {
    fn run(&mut self) {
        while self.pos < self.bytes.len() {
            let start = self.pos;
            let kind = self.next_kind(start);
            debug_assert!(self.pos > start, "le lexer doit toujours avancer");
            self.tokens.push(Token {
                kind,
                span: Span::new(start, self.pos),
            });
        }
        let end = self.bytes.len();
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            span: Span::new(end, end),
        });
    }

    /// Octet à `pos + offset`, ou `None` en fin de fichier.
    fn byte(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    fn current_char(&self) -> char {
        self.src[self.pos..]
            .chars()
            .next()
            .expect("pos est dans le texte")
    }

    fn report(&mut self, diag: Diagnostic) {
        self.diagnostics.push(diag);
    }

    fn next_kind(&mut self, start: usize) -> TokenKind {
        let b = self.bytes[self.pos];
        match b {
            b'\n' => {
                self.pos += 1;
                TokenKind::Newline
            }
            b'\r' if self.byte(1) == Some(b'\n') => {
                self.pos += 2;
                TokenKind::Newline
            }
            b' ' | b'\t' | b'\r' => {
                self.eat_whitespace();
                TokenKind::Whitespace
            }
            b'-' if self.byte(1) == Some(b'-') => {
                self.eat_line();
                TokenKind::Comment
            }
            b'/' if self.byte(1) == Some(b'/') => {
                self.eat_line();
                self.report(
                    Diagnostic::error(
                        codes::FOREIGN_SYNTAX,
                        "les commentaires s'écrivent avec `--`, pas `//`",
                        Span::new(start, start + 2),
                    )
                    .with_fix(
                        "remplacer `//` par `--`",
                        Span::new(start, start + 2),
                        "--",
                    ),
                );
                TokenKind::Comment
            }
            b'"' => self.lex_text(start),
            b'0'..=b'9' => self.lex_number(start),
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.lex_word(start),
            0x80..=0xFF => {
                let c = self.current_char();
                if c.is_alphabetic() {
                    self.lex_word(start)
                } else {
                    self.pos += c.len_utf8();
                    self.unexpected(start, c)
                }
            }
            _ => self.lex_punct(start),
        }
    }

    fn eat_whitespace(&mut self) {
        while let Some(b) = self.byte(0) {
            let lone_cr = b == b'\r' && self.byte(1) != Some(b'\n');
            if b == b' ' || b == b'\t' || lone_cr {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    /// Avance jusqu'à la fin de la ligne, sans consommer le retour à la ligne.
    fn eat_line(&mut self) {
        while let Some(b) = self.byte(0) {
            if b == b'\n' || (b == b'\r' && self.byte(1) == Some(b'\n')) {
                break;
            }
            self.pos += 1;
        }
    }

    fn unexpected(&mut self, start: usize, c: char) -> TokenKind {
        self.report(Diagnostic::error(
            codes::UNEXPECTED_CHAR,
            format!("caractère inattendu `{}`", c.escape_debug()),
            Span::new(start, self.pos),
        ));
        TokenKind::Error
    }

    /// Symbole venu d'un autre langage : diagnostic A0008, correctif si possible.
    fn foreign(
        &mut self,
        start: usize,
        len: usize,
        message: &str,
        replacement: Option<&str>,
    ) -> TokenKind {
        self.pos += len;
        let span = Span::new(start, self.pos);
        let mut diag = Diagnostic::error(codes::FOREIGN_SYNTAX, message, span);
        if let Some(r) = replacement {
            let fix_message = if r.is_empty() {
                format!("supprimer `{}`", &self.src[span.range()])
            } else {
                format!("remplacer `{}` par `{}`", &self.src[span.range()], r.trim())
            };
            diag = diag.with_fix(fix_message, span, r);
        }
        self.report(diag);
        TokenKind::Error
    }

    fn lex_punct(&mut self, start: usize) -> TokenKind {
        use TokenKind::*;
        let b = self.bytes[self.pos];
        let next = self.byte(1);

        // Symboles de deux caractères (valides ou étrangers).
        let two = match (b, next) {
            (b'=', Some(b'=')) => Some(EqEq),
            (b'!', Some(b'=')) => Some(NotEq),
            (b'<', Some(b'=')) => Some(Le),
            (b'>', Some(b'=')) => Some(Ge),
            _ => None,
        };
        if let Some(kind) = two {
            self.pos += 2;
            return kind;
        }
        match (b, next) {
            (b'&', Some(b'&')) => {
                return self.foreign(start, 2, "`&&` n'existe pas en Arawn : écrire `and`", Some("and"))
            }
            (b'|', Some(b'|')) => {
                return self.foreign(start, 2, "`||` n'existe pas en Arawn : écrire `or`", Some("or"))
            }
            (b'-', Some(b'>')) => {
                return self.foreign(
                    start,
                    2,
                    "`->` n'existe pas en Arawn : le type de retour se déclare avec `returns` dans l'en-tête",
                    None,
                )
            }
            (b'=', Some(b'>')) => {
                return self.foreign(start, 2, "`=>` n'existe pas en Arawn : après un `case`, écrire `then`", Some("then"))
            }
            (b':', Some(b':')) => {
                return self.foreign(start, 2, "`::` n'existe pas en Arawn : les chemins s'écrivent avec `.`", Some("."))
            }
            (b'+' | b'-' | b'*' | b'/' | b'%', Some(b'=')) => {
                return self.foreign(
                    start,
                    2,
                    "pas d'affectation composée en Arawn : écrire `set x = x + valeur`",
                    None,
                )
            }
            (b'/', Some(b'*')) => {
                return self.foreign(
                    start,
                    2,
                    "pas de commentaire en bloc en Arawn : commencer chaque ligne par `--`",
                    None,
                )
            }
            _ => {}
        }

        let kind = match b {
            b'(' => LParen,
            b')' => RParen,
            b'[' => LBracket,
            b']' => RBracket,
            b'{' => LBrace,
            b'}' => RBrace,
            b',' => Comma,
            b'.' => Dot,
            b':' => Colon,
            b'=' => Eq,
            b'<' => Lt,
            b'>' => Gt,
            b'+' => Plus,
            b'-' => Minus,
            b'*' => Star,
            b'/' => Slash,
            b'%' => Percent,
            b'&' => Amp,
            b'!' => {
                return self.foreign(start, 1, "`!` n'existe pas en Arawn : écrire `not`", Some("not "))
            }
            b'?' => {
                return self.foreign(
                    start,
                    1,
                    "`?` n'existe pas en Arawn : la propagation d'erreur s'écrit `try expression`",
                    None,
                )
            }
            b';' => {
                return self.foreign(
                    start,
                    1,
                    "pas de `;` en Arawn : une instruction se termine par un retour à la ligne",
                    Some(""),
                )
            }
            b'\'' => {
                return self.foreign(
                    start,
                    1,
                    "pas d'apostrophe en Arawn : ni lifetimes, ni caractères entre `'` (utiliser une chaîne \"...\")",
                    None,
                )
            }
            b'#' => {
                return self.foreign(start, 1, "les commentaires s'écrivent avec `--`, pas `#`", Some("--"))
            }
            b'|' => {
                return self.foreign(start, 1, "`|` n'existe pas en Arawn : écrire `or`, ou un `case` par motif", None)
            }
            _ => {
                let c = self.current_char();
                self.pos += c.len_utf8();
                return self.unexpected(start, c);
            }
        };
        self.pos += 1;
        kind
    }

    fn lex_word(&mut self, start: usize) -> TokenKind {
        let mut non_ascii = false;
        while let Some(b) = self.byte(0) {
            if b.is_ascii_alphanumeric() || b == b'_' {
                self.pos += 1;
            } else if b >= 0x80 && self.current_char().is_alphanumeric() {
                non_ascii = true;
                self.pos += self.current_char().len_utf8();
            } else {
                break;
            }
        }
        let text = &self.src[start..self.pos];
        let span = Span::new(start, self.pos);

        if text == "_" {
            return TokenKind::Underscore;
        }
        let trimmed = text.trim_start_matches('_');
        let upper = trimmed.chars().next().is_some_and(char::is_uppercase);
        let kind = if upper {
            TokenKind::UpperIdent
        } else {
            TokenKind::Ident
        };

        if non_ascii {
            self.report(Diagnostic::error(
                codes::NON_ASCII_IDENT,
                format!("`{text}` : les identifiants n'utilisent que des caractères ASCII (a-z, A-Z, 0-9, _)"),
                span,
            ));
            return kind;
        }
        if trimmed.len() != text.len() {
            let mut diag = Diagnostic::error(
                codes::WRONG_CASE,
                format!("`{text}` : un identifiant ne commence pas par `_`"),
                span,
            );
            if !trimmed.is_empty() {
                diag = diag.with_fix(format!("renommer en `{trimmed}`"), span, trimmed);
            }
            self.report(diag);
            return kind;
        }

        if !upper {
            if let Some(keyword) = TokenKind::keyword(text) {
                return keyword;
            }
            if !casing::is_snake(text) {
                let fixed = casing::to_snake(text);
                self.report(
                    Diagnostic::error(
                        codes::WRONG_CASE,
                        format!("`{text}` n'est pas en snake_case (variables, fonctions, champs, modules)"),
                        span,
                    )
                    .with_fix(format!("renommer en `{fixed}`"), span, fixed.clone()),
                );
            }
        } else if text == "Self" {
            return TokenKind::KwSelfType;
        } else if !casing::is_pascal(text) && !casing::is_upper_snake(text) {
            let fixed = casing::fix_upper(text);
            self.report(
                Diagnostic::error(
                    codes::WRONG_CASE,
                    format!("`{text}` n'est ni en PascalCase (types, variantes) ni en UPPER_SNAKE (constantes)"),
                    span,
                )
                .with_fix(format!("renommer en `{fixed}`"), span, fixed.clone()),
            );
        }
        kind
    }

    fn eat_while(&mut self, pred: impl Fn(u8) -> bool) {
        while self.byte(0).is_some_and(&pred) {
            self.pos += 1;
        }
    }

    fn lex_number(&mut self, start: usize) -> TokenKind {
        let mut kind = TokenKind::Int;
        let mut radix_digit: fn(u8) -> bool = |b| b.is_ascii_digit();

        if self.bytes[self.pos] == b'0' && matches!(self.byte(1), Some(b'x' | b'b')) {
            let hex = self.byte(1) == Some(b'x');
            radix_digit = if hex {
                |b| b.is_ascii_hexdigit()
            } else {
                |b| b == b'0' || b == b'1'
            };
            self.pos += 2;
            let digits_start = self.pos;
            self.eat_while(|b| radix_digit(b) || b == b'_');
            if !self.src[digits_start..self.pos].bytes().any(radix_digit) {
                self.report(Diagnostic::error(
                    codes::MALFORMED_NUMBER,
                    format!(
                        "`{}` doit être suivi d'au moins un chiffre {}",
                        &self.src[start..digits_start],
                        if hex {
                            "hexadécimal"
                        } else {
                            "binaire (0 ou 1)"
                        }
                    ),
                    Span::new(start, self.pos),
                ));
            }
        } else {
            self.eat_while(|b| b.is_ascii_digit() || b == b'_');
            if self.byte(0) == Some(b'.') && self.byte(1).is_some_and(|b| b.is_ascii_digit()) {
                kind = TokenKind::Float;
                self.pos += 1;
                self.eat_while(|b| b.is_ascii_digit() || b == b'_');
                if matches!(self.byte(0), Some(b'e' | b'E')) {
                    let save = self.pos;
                    self.pos += 1;
                    if matches!(self.byte(0), Some(b'+' | b'-')) {
                        self.pos += 1;
                    }
                    if self.byte(0).is_some_and(|b| b.is_ascii_digit()) {
                        self.eat_while(|b| b.is_ascii_digit());
                    } else {
                        self.pos = save;
                    }
                }
            }
        }
        let number_end = self.pos;

        // Séparateurs `_` : uniquement entre deux chiffres.
        let text = &self.src[start..number_end];
        let tb = text.as_bytes();
        let bad_underscore = tb.iter().enumerate().any(|(i, &b)| {
            b == b'_'
                && !(i > 0
                    && radix_digit(tb[i - 1])
                    && tb.get(i + 1).copied().is_some_and(radix_digit))
        });
        if bad_underscore {
            let span = Span::new(start, number_end);
            self.report(
                Diagnostic::error(
                    codes::MALFORMED_NUMBER,
                    format!("`{text}` : le séparateur `_` doit se trouver entre deux chiffres"),
                    span,
                )
                .with_fix(
                    format!("écrire `{}`", text.replace('_', "")),
                    span,
                    text.replace('_', ""),
                ),
            );
        }

        // Suffixe collé (10u32, 3px…) : interdit.
        if self
            .byte(0)
            .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            self.eat_while(|b| b.is_ascii_alphanumeric() || b == b'_');
            let span = Span::new(number_end, self.pos);
            let suffix = &self.src[span.range()];
            self.report(
                Diagnostic::error(
                    codes::NUMBER_SUFFIX,
                    format!(
                        "suffixe `{suffix}` interdit après un nombre : le type se donne par annotation (`let x: U32 = 10`)"
                    ),
                    span,
                )
                .with_fix(format!("supprimer `{suffix}`"), span, ""),
            );
        }
        kind
    }

    fn lex_text(&mut self, start: usize) -> TokenKind {
        self.pos += 1; // guillemet ouvrant
        loop {
            match self.byte(0) {
                None | Some(b'\n') => break,
                Some(b'\r') if self.byte(1) == Some(b'\n') => break,
                Some(b'"') => {
                    self.pos += 1;
                    return TokenKind::Text;
                }
                Some(b'\\') => self.lex_escape(),
                Some(_) => self.pos += self.current_char().len_utf8(),
            }
        }
        self.report(
            Diagnostic::error(
                codes::UNTERMINATED_TEXT,
                "chaîne non terminée : il manque `\"` avant la fin de la ligne",
                Span::new(start, self.pos),
            )
            .with_fix(
                "fermer la chaîne avec `\"`",
                Span::new(self.pos, self.pos),
                "\"",
            ),
        );
        TokenKind::Text
    }

    fn lex_escape(&mut self) {
        let esc_start = self.pos;
        self.pos += 1; // barre oblique inverse
        match self.byte(0) {
            Some(b'n' | b't' | b'r' | b'0' | b'"' | b'\\') => self.pos += 1,
            Some(b'u') => {
                self.pos += 1;
                let mut valid = false;
                if self.byte(0) == Some(b'{') {
                    self.pos += 1;
                    let hex_start = self.pos;
                    self.eat_while(|b| b.is_ascii_hexdigit());
                    let hex = &self.src[hex_start..self.pos];
                    if self.byte(0) == Some(b'}') {
                        self.pos += 1;
                        valid = (1..=6).contains(&hex.len())
                            && u32::from_str_radix(hex, 16)
                                .ok()
                                .and_then(char::from_u32)
                                .is_some();
                    }
                }
                if !valid {
                    self.report(Diagnostic::error(
                        codes::INVALID_ESCAPE,
                        "échappement Unicode invalide : attendu `\\u{XXXX}` (1 à 6 chiffres hexadécimaux, code valide)",
                        Span::new(esc_start, self.pos),
                    ));
                }
            }
            None | Some(b'\n' | b'\r') => {
                self.report(Diagnostic::error(
                    codes::INVALID_ESCAPE,
                    "échappement incomplet en fin de ligne",
                    Span::new(esc_start, self.pos),
                ));
            }
            Some(_) => {
                let c = self.current_char();
                self.pos += c.len_utf8();
                let span = Span::new(esc_start, self.pos);
                self.report(
                    Diagnostic::error(
                        codes::INVALID_ESCAPE,
                        format!(
                            "échappement `\\{c}` inconnu ; valides : \\n \\t \\r \\0 \\\" \\\\ \\u{{…}}"
                        ),
                        span,
                    )
                    .with_fix(
                        format!("doubler la barre oblique inverse : `\\\\{c}`"),
                        span,
                        format!("\\\\{c}"),
                    ),
                );
            }
        }
    }
}
