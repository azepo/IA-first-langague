# 07 — Feuille de route

| # | Étape | Livrable | Statut |
|---|-------|----------|--------|
| 1 | Spécification v0 | `spec/grammaire-v0.ebnf`, `docs/02-syntaxe.md`, `exemples/` | brouillon fait, à relire |
| 2 | Lexer | `arawn_lexer` + tests (casse imposée, fins de ligne, littéraux) | **fait** (21 tests + 5 unitaires, clippy propre) |
| 3 | Parser + CST + AST | `arawn_syntax`, récupération d'erreurs, contrôle des `end nom` | à faire |
| 4 | Formateur canonique | `arawn fmt`, idempotence testée | à faire |
| 5 | Génération Rust naïve | `arawn emit` sans typage (rustc détecte les erreurs) + source map | à faire |
| 6 | Diagnostics JSON + remontée des erreurs rustc | `arawn_diag`, `arawn check` | à faire |
| 7 | Résolution des noms + typage local | `arawn_hir`, `arawn_types` | à faire |
| 8 | Modes own/view/edit + vérification des emprunts | erreurs avant rustc | à faire |
| 9 | Effets + capacités du manifeste | `arawn.toml`, vérification à trois niveaux | à faire |
| 10 | Contrats, examples, properties | asserts, `#[test]`, `proptest` | à faire |
| 11 | Lints IA | taille, intent, exhaustivité sans joker | à faire |
| 12 | `summary`, `holes`, `explain` | commandes pour agents | à faire |
| 13 | Patchs structurés | `apply_patch` | à faire |
| 14 | Serveur agent (MCP) | `arawn_agent` | à faire |
| 15 | Interfaces, génériques, `extern` | interop crates | à faire |
| 16 | Lecture du Gherkin + contrôle des blocs `scenario` | A0300–A0305 | à faire |
| 17 | `arawn verify` + rapport de développement | rapport `.md` + `.json`, empreintes | à faire |
| 18 | Expérience comparative | voir [08-experience.md](08-experience.md) | à faire |

Priorité réelle : le chemin **Gherkin → rapport** est l'objectif du projet. Dès que l'étape 5
(génération Rust) fonctionne, on fait les étapes 16 et 17 dans une version simple, puis on enrichit.

Après l'étape 5, la chaîne complète fonctionne de bout en bout (`.ara` → Rust → binaire). Les
étapes suivantes ajoutent les vérifications côté Arawn.
