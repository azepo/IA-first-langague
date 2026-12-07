# 04 — Mécanismes spécifiques aux agents IA

Ces mécanismes ne viennent pas de Rust. Ils existent pour que des agents écrivent, modifient et
vérifient du code de façon fiable. Statut : **v0** = dans la première version, **plus tard** = prévu.

## M1 — Identité stable des éléments (v0)
- Chaque élément a un **chemin qualifié unique** : `bank.account.transfer`, `bank.account.Account.balance`.
- Pas de surcharge, pas de masquage : un chemin désigne exactement un élément.
- `arawn.lock` stocke un **hash de contenu** par élément, ce qui permet de voir précisément ce qui a changé.

## M2 — En-têtes auto-suffisants et résumé de module (v0)
- `arawn summary <module>` produit la carte du module : signatures, intentions, effets et contrats,
  **sans les corps**. Un agent charge ce résumé plutôt que les fichiers entiers, ce qui économise des tokens.

## M3 — Blocs fermés et nommés (v0)
- `end fn nom`, `end type Nom`, `end if`, `end match`… Le parser vérifie que le nom correspond.
  Une fermeture mal placée produit une erreur **précise** plutôt qu'une cascade d'erreurs.

## M4 — Arguments nommés et modes à l'appel (v0)
- Voir [02-syntaxe.md](02-syntaxe.md). L'appel indique à lui seul qui possède, qui lit et qui modifie.

## M5 — Intention obligatoire (v0)
- `intent "..."` sur le module, chaque type, chaque fonction et chaque interface.
- Elle devient la documentation Rust (`///`). Un agent peut régénérer un corps à partir de
  l'intention et des contrats.

## M6 — Effets et capacités (v0)
- Voir [03-securite.md](03-securite.md) §4. Pour un agent, c'est un garde-fou : il ne peut pas
  ajouter discrètement un accès réseau ou disque.

## M7 — Contrats et exemples (v0 pour l'exécution, plus tard pour la preuve)
- `requires`, `ensures`, `invariant`, `old(...)`, `result`, `example`, `test`, `property`.
- Lint : toute fonction exportée doit avoir au moins un `example`.

## M8 — Trous typés `todo` (v0)
- `arawn holes` renvoie en JSON, pour chaque trou : le type attendu, les variables en portée avec
  leur mode, et les fonctions disponibles qui renvoient ce type.
- Permet une génération **incrémentale** : d'abord le squelette, puis on remplit trou par trou.

## M9 — Diagnostics machine-first (v0)
- Chaque erreur a un **code stable** (`A0123`), un message, des positions et une liste de
  **correctifs applicables** sous forme de patch.
- `arawn explain A0123` donne l'explication et des exemples avant/après.
- Les erreurs de `rustc`, `clippy` et des tests sont **ramenées** vers les positions dans le `.ara`.

## M10 — Patchs structurés (plus tard, prioritaire)
- Au lieu de diffs textuels, l'agent envoie des opérations :
  ```json
  { "op": "replace_body", "target": "bank.account.transfer", "body": "..." }
  { "op": "add_variant", "target": "bank.account.TransferError", "variant": "Frozen" }
  { "op": "add_param", "target": "...", "param": "...", "update_callers": true }
  ```
- Le compilateur applique les opérations, reformate et vérifie. Si une étape échoue, rien n'est écrit.

## M11 — Forme canonique (v0)
- Formater revient à parser puis réimprimer. `arawn check` signale le code non canonique, et
  `arawn fmt` le corrige.
- Deux agents qui écrivent la même logique produisent le même texte, donc des diffs minimaux.

## M12 — Scénarios Gherkin et rapport de preuve (v0, prioritaire)
- Remplace l'ancienne « revue humaine du Rust » : l'humain valide le Gherkin et le rapport, pas le code.
- Blocs `scenario` / `step` liés au Gherkin par identifiant ; texte des étapes vérifié mot pour mot.
- `arawn verify` produit le rapport de développement, avec empreintes et commande de reproduction.
- Règle de justification : toute fonction exportée doit être atteinte par un scénario.
- Détails : [10-gherkin-et-rapports.md](10-gherkin-et-rapports.md).

## M13 — Limites de taille (v0, lint)
- Par défaut : 60 lignes par fonction, 4 niveaux d'imbrication, 6 paramètres. Ces limites sont réglables.
- Elles obligent à découper en petites unités, plus faciles à générer et à vérifier.

## M14 — Exhaustivité sans joker (v0)
- Le joker `_` est interdit sur les `choice` du paquet. Ajouter une variante fait apparaître
  **tous** les endroits à mettre à jour : c'est une liste de tâches pour l'agent.

## M15 — Interface outillée pour agents (plus tard)
- Le serveur `arawn agent` (JSON-RPC ou MCP) expose : `check`, `summary`, `holes`, `apply_patch`,
  `explain`, `emit_rust`, `run_tests`, `verify` (rapport), `scenarios` (état de chaque scénario).
- C'est l'équivalent d'un LSP, conçu pour des agents plutôt que pour un éditeur.

## M16 — Éditions du langage (v0)
- `edition = "2027"` dans le manifeste. Le langage peut évoluer sans casser l'existant, et un agent
  sait quelle version de la syntaxe utiliser.

## Pistes à étudier
- Vérification statique des contrats (SMT) pour certaines fonctions.
- Annotations de coût (complexité attendue) vérifiées par des benchmarks.
- Provenance (quel agent ou modèle a écrit quoi) dans un fichier séparé, jamais dans la source.
- Un IR textuel compact, encore plus économe en tokens, comme format d'échange.
