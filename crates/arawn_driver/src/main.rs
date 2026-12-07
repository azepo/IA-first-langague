//! `arawn` : interface en ligne de commande.
//!
//! Sortie JSON par défaut (pour les agents), texte avec `--human`.

use std::process::ExitCode;

use arawn_diag::{codes, diagnostic_json, json_string, render_text, LineIndex};
use arawn_lexer::lex;

const USAGE: &str = "\
usage :
  arawn lex <fichier.ara> [--human] [--trivia]   découpe en jetons
  arawn explain <code>                           explique un code d'erreur (ex. A0005)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let positional: Vec<&str> = args
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();

    match positional.as_slice() {
        ["lex", file] => run_lex(file, flag("--human"), flag("--trivia")),
        ["explain", code] => match codes::explain(code) {
            Some(text) => {
                println!("{text}");
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("code inconnu : {code}");
                ExitCode::from(2)
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run_lex(file: &str, human: bool, trivia: bool) -> ExitCode {
    let source = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("impossible de lire {file} : {e}");
            return ExitCode::from(2);
        }
    };
    let lexed = lex(&source);
    let index = LineIndex::new(&source);

    if human {
        for t in lexed
            .tokens
            .iter()
            .filter(|t| trivia || !t.kind.is_trivia())
        {
            let (line, column) = index.line_col(t.span.start);
            println!(
                "{line:>4}:{column:<3} {:<12} {}",
                format!("{:?}", t.kind),
                source[t.span.range()].escape_debug()
            );
        }
        for d in &lexed.diagnostics {
            eprintln!("{}", render_text(d, file, &index));
        }
    } else {
        let tokens: Vec<String> = lexed
            .tokens
            .iter()
            .filter(|t| trivia || !t.kind.is_trivia())
            .map(|t| {
                let (line, column) = index.line_col(t.span.start);
                format!(
                    "{{\"kind\":\"{:?}\",\"text\":{},\"line\":{line},\"column\":{column}}}",
                    t.kind,
                    json_string(&source[t.span.range()])
                )
            })
            .collect();
        let diagnostics: Vec<String> = lexed
            .diagnostics
            .iter()
            .map(|d| diagnostic_json(d, file, &index))
            .collect();
        println!(
            "{{\"file\":{},\"tokens\":[{}],\"diagnostics\":[{}]}}",
            json_string(file),
            tokens.join(","),
            diagnostics.join(",")
        );
    }

    if lexed.has_errors() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
