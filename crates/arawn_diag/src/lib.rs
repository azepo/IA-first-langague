//! Modèle de diagnostics commun à tout le compilateur Arawn.
//!
//! Un diagnostic a un code stable (`A0001`…), un message, une position et
//! des correctifs applicables. Deux rendus : JSON (par défaut, pour les
//! agents) et texte (pour l'humain).

pub mod codes;

use std::fmt::Write as _;
use std::ops::Range;

/// Intervalle d'octets `[start, end)` dans un fichier source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    /// Crée un intervalle. Les fichiers sources sont limités à 4 Gio.
    pub fn new(start: usize, end: usize) -> Self {
        debug_assert!(start <= end);
        Span {
            start: u32::try_from(start).expect("fichier source trop grand (> 4 Gio)"),
            end: u32::try_from(end).expect("fichier source trop grand (> 4 Gio)"),
        }
    }

    pub fn range(self) -> Range<usize> {
        self.start as usize..self.end as usize
    }

    pub fn len(self) -> usize {
        (self.end - self.start) as usize
    }

    pub fn is_empty(self) -> bool {
        self.start == self.end
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// Correctif applicable automatiquement : remplacer `span` par `replacement`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub message: String,
    pub span: Span,
    pub replacement: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub fixes: Vec<Fix>,
}

impl Diagnostic {
    pub fn error(code: &'static str, message: impl Into<String>, span: Span) -> Self {
        Diagnostic {
            code,
            severity: Severity::Error,
            message: message.into(),
            span,
            fixes: Vec::new(),
        }
    }

    pub fn with_fix(
        mut self,
        message: impl Into<String>,
        span: Span,
        replacement: impl Into<String>,
    ) -> Self {
        self.fixes.push(Fix {
            message: message.into(),
            span,
            replacement: replacement.into(),
        });
        self
    }
}

/// Conversion d'un décalage en octets vers (ligne, colonne), toutes deux à partir de 1.
/// La colonne compte des caractères, pas des octets.
pub struct LineIndex<'a> {
    text: &'a str,
    line_starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(text: &'a str) -> Self {
        let mut line_starts = vec![0];
        line_starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
        LineIndex { text, line_starts }
    }

    pub fn line_col(&self, offset: u32) -> (usize, usize) {
        let offset = (offset as usize).min(self.text.len());
        let line = self.line_starts.partition_point(|&s| s <= offset) - 1;
        let column = self.text[self.line_starts[line]..offset].chars().count() + 1;
        (line + 1, column)
    }

    /// Texte de la ligne `line` (à partir de 1), sans le retour à la ligne.
    pub fn line_text(&self, line: usize) -> &'a str {
        let start = self.line_starts[line - 1];
        let end = self
            .line_starts
            .get(line)
            .map_or(self.text.len(), |&next| next - 1);
        self.text[start..end].trim_end_matches('\r')
    }
}

/// Échappe une chaîne pour l'inclure dans du JSON.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Rendu JSON d'un diagnostic (un objet).
pub fn diagnostic_json(diag: &Diagnostic, file: &str, index: &LineIndex) -> String {
    let (sl, sc) = index.line_col(diag.span.start);
    let (el, ec) = index.line_col(diag.span.end);
    let fixes: Vec<String> = diag
        .fixes
        .iter()
        .map(|f| {
            format!(
                "{{\"message\":{},\"span\":[{},{}],\"replacement\":{}}}",
                json_string(&f.message),
                f.span.start,
                f.span.end,
                json_string(&f.replacement)
            )
        })
        .collect();
    format!(
        "{{\"code\":{},\"severity\":{},\"message\":{},\"file\":{},\
         \"start\":{{\"line\":{sl},\"column\":{sc}}},\"end\":{{\"line\":{el},\"column\":{ec}}},\
         \"span\":[{},{}],\"fixes\":[{}]}}",
        json_string(diag.code),
        json_string(diag.severity.as_str()),
        json_string(&diag.message),
        json_string(file),
        diag.span.start,
        diag.span.end,
        fixes.join(",")
    )
}

/// Rendu texte d'un diagnostic, pour l'humain.
pub fn render_text(diag: &Diagnostic, file: &str, index: &LineIndex) -> String {
    let (line, column) = index.line_col(diag.span.start);
    let line_text = index.line_text(line);
    let width = line.to_string().len();
    let (end_line, end_column) = index.line_col(diag.span.end);
    let carets = if end_line == line {
        end_column.saturating_sub(column).max(1)
    } else {
        line_text.chars().count().saturating_sub(column - 1).max(1)
    };

    let mut out = String::new();
    let _ = writeln!(
        out,
        "{}[{}]: {}",
        diag.severity.as_str(),
        diag.code,
        diag.message
    );
    let _ = writeln!(out, "{:width$}--> {file}:{line}:{column}", "");
    let _ = writeln!(out, "{:width$} |", "");
    let _ = writeln!(out, "{line} | {line_text}");
    let _ = writeln!(
        out,
        "{:width$} | {}{}",
        "",
        " ".repeat(column - 1),
        "^".repeat(carets)
    );
    // Le message d'un correctif décrit déjà le remplacement (« renommer en `x` »).
    for fix in &diag.fixes {
        let _ = writeln!(out, "{:width$} = correctif : {}", "", fix.message);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_col_counts_characters() {
        let text = "ab\né€x\n";
        let index = LineIndex::new(text);
        assert_eq!(index.line_col(0), (1, 1));
        assert_eq!(index.line_col(3), (2, 1));
        let x = text.find('x').unwrap() as u32;
        assert_eq!(index.line_col(x), (2, 3));
        assert_eq!(index.line_text(2), "é€x");
    }

    #[test]
    fn json_escapes_control_characters() {
        assert_eq!(json_string("a\"b\\\n\u{1}"), "\"a\\\"b\\\\\\n\\u0001\"");
    }

    #[test]
    fn text_render_points_at_span() {
        let text = "let myVar = 1\n";
        let index = LineIndex::new(text);
        let diag = Diagnostic::error("A0005", "casse", Span::new(4, 9)).with_fix(
            "renommer en `my_var`",
            Span::new(4, 9),
            "my_var",
        );
        let out = render_text(&diag, "x.ara", &index);
        assert!(out.contains("--> x.ara:1:5"));
        assert!(out.contains("    ^^^^^"));
        assert!(out.contains("`my_var`"));
    }
}
