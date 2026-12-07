# Contexte du projet : Arawn, langage « IA-first »

> Fichier d'entrée à relire en début de session (humain ou assistant IA).
> Langage : **Arawn** — extension **`.ara`**.

## En une phrase

Arawn est un langage **écrit et lu uniquement par des agents IA**. Sa syntaxe est optimisée pour
eux, même au prix de la lisibilité humaine. Il reprend les **garanties de sécurité de Rust**
(ownership, emprunts, pas de null, pas de data race, erreurs explicites) et y ajoute des
**mécanismes propres aux IA** (effets, contrats, trous typés, édition structurée…).

## Le modèle de travail

```
HUMAIN : Gherkin (.feature)  ─▶  AGENT : code Arawn (.ara)  ─▶  arawn verify  ─▶  HUMAIN : rapport de développement
         = le besoin                  + blocs scenario            (compile en Rust,      = preuve de résolution
                                                                   exécute, mesure)        scénario par scénario
```

- **Entrée** : des scénarios Gherkin écrits par l'humain.
- **Sortie** : un rapport (Markdown + JSON) qui prouve, scénario par scénario, que le besoin est résolu.
- L'humain ne lit pas l'Arawn. Le Rust généré sert à l'exécution et aux outils (`rustc`, `clippy`,
  tests, `miri`) ; il reste consultable pour un audit. Détails : [docs/10-gherkin-et-rapports.md](docs/10-gherkin-et-rapports.md).

## Ce qu'Arawn n'est PAS

- Ce n'est pas « Rust avec une autre syntaxe » : la surface est spécifique (blocs fermés et nommés,
  arguments nommés, modes de passage en mots-clés, pas de symboles rares…).
- Ce n'est pas fait pour des humains : rien n'y est choisi pour la lisibilité humaine. Chaque choix
  de syntaxe se justifie par la fiabilité ou le coût pour un agent (et se mesure, voir docs/08).
- Le Rust généré n'est pas le code source : on ne le modifie jamais à la main.

## Plan de la documentation

| Fichier | Contenu |
|---------|---------|
| [docs/01-principes.md](docs/01-principes.md) | Principes de conception IA-first et leur justification |
| [docs/02-syntaxe.md](docs/02-syntaxe.md) | Guide de la syntaxe, avec exemples |
| [docs/03-securite.md](docs/03-securite.md) | Modèle de sécurité inspiré de Rust (ownership, emprunts, effets, concurrence) |
| [docs/04-mecanismes-ia.md](docs/04-mecanismes-ia.md) | Mécanismes spécifiques aux agents IA |
| [docs/05-compilateur.md](docs/05-compilateur.md) | Architecture du compilateur : lexer, parser, AST, HIR, typage… |
| [docs/06-backend-rust.md](docs/06-backend-rust.md) | Traduction Arawn → Rust, source map, remontée des erreurs |
| [docs/07-feuille-de-route.md](docs/07-feuille-de-route.md) | Étapes de réalisation |
| [docs/08-experience.md](docs/08-experience.md) | Protocole de mesure : Arawn contre Rust direct |
| [docs/09-decisions.md](docs/09-decisions.md) | Journal des décisions (à compléter à chaque choix) |
| [docs/10-gherkin-et-rapports.md](docs/10-gherkin-et-rapports.md) | Entrée Gherkin, blocs `scenario`, rapport de développement |
| [spec/grammaire-v0.ebnf](spec/grammaire-v0.ebnf) | Grammaire formelle v0 |
| [exemples/](exemples/) | Programmes `.ara` de référence (futurs tests du parser) |

## Règles pour les assistants qui travaillent sur ce projet

1. Toute décision de conception est consignée dans `docs/09-decisions.md` (numéro, choix, raison).
2. Une modification de syntaxe met à jour **en même temps** `spec/grammaire-v0.ebnf`, `docs/02-syntaxe.md`
   et les exemples.
3. Le compilateur lui-même est écrit en Rust. Ce Rust-là est du code normal, relu par l'humain.

## État actuel

- 2026-12-07 : contexte créé. Nom choisi : Arawn (`.ara`).
- 2026-12-07 : la surface du langage n'imite plus Rust (décision D2). Documentation découpée,
  grammaire v0 et premier exemple écrits.
- 2026-12-07 : **lexer terminé** (`crates/arawn_lexer`), avec diagnostics (`crates/arawn_diag`) et
  CLI `arawn` (`crates/arawn_driver`). Rust installé dans WSL via rustup (`source ~/.cargo/env`).
  Décisions D18 à D23.
- 2026-12-07 : **nouveau modèle** : entrée Gherkin, sortie rapport de développement ; l'humain ne
  lit plus l'Arawn (D24 à D28). Mots-clés `scenario` / `step` ajoutés au lexer.
- **Prochaine étape** : parser + CST + AST (étape 3 de la feuille de route).
