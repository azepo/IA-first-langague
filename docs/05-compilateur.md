# 05 — Architecture du compilateur

Oui, il faut un front-end classique : lexer, parser, AST, résolution des noms, typage. Le back-end
**émet du Rust** au lieu de code machine.
Le compilateur (`arawnc`) est écrit en **Rust**.

## Pipeline

```
fichier .ara
  │
  ├─ 1. Lexer               → jetons sans perte avec positions     [écrit à la main — FAIT]
  ├─ 2. Parser              → CST sans perte (commentaires inclus) [rowan, descente récursive]
  ├─ 3. AST                 → vue typée sur le CST
  ├─ 4. Résolution des noms → modules, imports, chemins qualifiés (M1)
  ├─ 5. HIR                 → désucrage : contrats, examples, yield, try
  ├─ 6. Typage              → inférence locale, interfaces, génériques
  ├─ 7. Effets              → effets utilisés ⊆ déclarés ⊆ module ⊆ paquet
  ├─ 8. Ownership/emprunts  → intra-procédural (modes own/view/edit)
  ├─ 9. Lints IA            → taille, exhaustivité sans joker, intent, exemples
  ├─10. Génération Rust     → AST Rust [syn/quote] → prettyplease
  │                           + source map positions .ara ↔ .rs
  └─11. Vérification        → cargo check, clippy, test
                              erreurs ramenées vers le .ara
```

## Points de conception

- **Récupération d'erreurs** dans le parser : on continue après une erreur pour toutes les
  signaler en une passe (utile pour un agent). Les `end <nom>` servent de points de resynchronisation.
- **CST sans perte** : nécessaire au formateur canonique (M11) et aux patchs structurés (M10).
- **Requêtes incrémentales** (`salsa`) : `check` doit rester rapide dans une boucle d'agent.
- **Diagnostics** : un seul modèle (`code`, `message`, `positions`, `correctifs`) avec deux rendus :
  JSON (par défaut pour les agents) et texte (`ariadne`) pour l'humain.

## Crates envisagées (workspace Cargo)

```
crates/
  arawn_lexer/      jetons, positions
  arawn_syntax/     parser, CST, AST, formateur
  arawn_hir/        résolution des noms, désucrage
  arawn_types/      typage, interfaces, effets, emprunts
  arawn_lints/      lints IA
  arawn_codegen/    HIR → Rust, source map
  arawn_diag/       diagnostics (JSON + texte)
  arawn_driver/     CLI : arawn check|fmt|build|test|emit|summary|holes|explain
  arawn_agent/      serveur pour agents (JSON-RPC / MCP)
tests/
  parse/            .ara → CST attendu (snapshots insta)
  ui/               .ara → diagnostics attendus
  codegen/          .ara → .rs attendu
  run/              .ara → sortie à l'exécution
```

Dépendances envisagées : `rowan`, `salsa`, `syn`, `quote`, `prettyplease`, `insta`.
Pour l'instant, aucune : lexer, diagnostics et JSON sont écrits à la main (décision D18).

## Lexer (fait)

- Crate `arawn_lexer`, fonction `lex(&str) -> Lexed { tokens, diagnostics }`.
- Sans perte : trivia `Whitespace` / `Comment` / `Newline` conservés ; dernier jeton `Eof`.
- Diagnostics A0001–A0008 (registre et explications dans `arawn_diag::codes`).
- CLI : `arawn lex <fichier> [--human] [--trivia]` et `arawn explain <code>`.
- Lancer les tests : `cargo test --workspace` (dans WSL, après `source ~/.cargo/env`).
