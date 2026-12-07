# 09 — Journal des décisions

Format : numéro, date, décision, raison. Une décision annulée est barrée, jamais supprimée.

| # | Date | Décision | Raison |
|---|------|----------|--------|
| D1 | 2026-12-07 | Le langage s'appelle **Arawn**, extension `.ara` | Choix du porteur du projet |
| D2 | 2026-12-07 | La surface **n'imite pas Rust** : elle est conçue pour les agents IA. Seules les **garanties** de Rust sont reprises | Écrire « du Rust bis » n'apporte rien ; l'intérêt est une syntaxe optimisée pour les LLM |
| D3 | 2026-12-07 | Le compilateur **génère du Rust** pour la relecture, la qualité et l'exécution | Relecture humaine sur un langage connu, outillage Rust gratuit |
| D4 | 2026-12-07 | Le compilateur est écrit en Rust | Écosystème adapté (logos, rowan, salsa, syn) et cohérence avec la cible |
| D5 | 2026-12-07 | Blocs fermés par `end <genre> [nom]`, pas d'accolades | Les LLM perdent la correspondance des accolades ; resynchronisation du parser |
| D6 | 2026-12-07 | Mots-clés en anglais courant | Bien connus et bien tokenisés par les modèles |
| D7 | 2026-12-07 | Modes `own` / `view` / `edit`, écrits à la déclaration **et** à l'appel | Raisonnement local sur la propriété |
| D8 | 2026-12-07 | Pas de lifetimes écrites ; pas de références dans les records en v1 | Première source d'erreurs des IA en Rust |
| D9 | 2026-12-07 | Arguments nommés obligatoires (plus d'un paramètre) ; pas de tuples | Supprime les erreurs d'ordre et de position |
| D10 | 2026-12-07 | Génériques entre `[ ]` | Pas d'ambiguïté avec les comparaisons |
| D11 | 2026-12-07 | Toute mutation passe par `set` ; pas de masquage de variables | Mutations repérables ; un nom = une valeur |
| D12 | 2026-12-07 | Pas de `unsafe` ; FFI seulement via `extern` vers du Rust relu par un humain | Frontière de confiance petite et visible |
| D13 | 2026-12-07 | `Map` et `Set` ordonnées par défaut ; temps et aléa sont des effets | Déterminisme |
| D14 | 2026-12-07 | Joker `_` interdit sur les `choice` du paquet | Ajouter un cas force la mise à jour de tous les `match` |
| D15 | 2026-12-07 | Visibilité uniquement via `exports` dans l'en-tête | Une seule source de vérité |
| D16 | 2026-12-07 | Fin d'instruction = retour à la ligne ; indentation sans signification | Pas de `;` oubliés, pas d'erreurs d'indentation |
| D17 | 2026-12-07 | `and` et `or` mélangés sans parenthèses : refusé | Pas de priorité implicite à deviner |
| D18 | 2026-12-07 | Lexer **écrit à la main**, sans `logos` ; aucune dépendance externe pour l'instant | Contrôle total des diagnostics (casse, syntaxe étrangère), compilation hors ligne |
| D19 | 2026-12-07 | Le lexer émet un seul genre `UpperIdent` pour PascalCase et UPPER_SNAKE ; le parser distingue type et constante selon le contexte | `U64`, `T`, `MAX` sont impossibles à classer par leur seule forme |
| D20 | 2026-12-07 | Mots-clés **contextuels** (restent des identifiants) : `allowed`, `rust`, `from`, `copy`, `result`, `old` | `from`, `result`… sont des noms de variables naturels (ex. `param from`) |
| D21 | 2026-12-07 | Le lexer émet `Newline` partout ; c'est le **parser** qui les ignore entre ( ) [ ] { } | Une parenthèse non fermée ne masque pas toute la suite du fichier : meilleure récupération |
| D22 | 2026-12-07 | Les symboles d'autres langages (`&&`, `\|\|`, `!`, `?`, `;`, `->`, `=>`, `::`, `//`, `#`, `+=`, `'`) produisent l'erreur A0008 avec l'équivalent Arawn et, si possible, un correctif | Ce sont les erreurs typiques d'un LLM entraîné sur Rust, C ou Python |
| D23 | 2026-12-07 | Pas de suffixe numérique (`10u32`) ; `_` seulement entre deux chiffres ; chaînes sur une seule ligne | Une seule façon d'écrire ; erreurs localisées |
| D24 | 2026-12-07 | **Entrée = Gherkin** écrit par l'humain ; **sortie = rapport de développement** prouvant la résolution de chaque scénario | Demande du porteur du projet : l'humain spécifie et contrôle, l'IA développe |
| D25 | 2026-12-07 | L'humain ne lit pas l'Arawn ; la lisibilité humaine n'est plus un critère de conception ; la relecture du Rust généré devient facultative (audit) | Le langage ne sert qu'aux agents |
| D26 | 2026-12-07 | Blocs `scenario "ID"` / `step "texte exact"` ; scénarios Gherkin identifiés par l'étiquette `@id:XXX` | Traçabilité stable, vérifiable mot pour mot |
| D27 | 2026-12-07 | Toute fonction exportée doit être atteinte par un scénario (A0305) | Empêche l'agent d'ajouter ce qui n'est pas demandé |
| D28 | 2026-12-07 | On ne compresse pas la syntaxe sans mesure : un raccourcissement n'est adopté que si l'expérience montre moins de tokens **et** autant de justesse | Un texte trop compact rend les LLM moins fiables |

## Questions ouvertes
- Les pièges arithmétiques (débordement) doivent-ils compter dans l'effet `panic` ?
  Actuellement non, pour que les fonctions de calcul restent pures.
- Interpolation de chaînes (`"solde : {balance}"`) en v0 ?
- Format exact des patchs structurés (JSON ? autre ?).
- Mode du receveur `self` déduit à l'appel : exception acceptable au principe D7 ?
- `intent` : à garder pour les agents (contexte), ou à remplacer par le lien vers les scénarios ?
- Étapes Gherkin réutilisables (définitions d'étapes avec paramètres, comme Cucumber) en plus des
  blocs `scenario` écrits en entier ?
- Syntaxe compacte (mots-clés courts, sans `intent`…) : à tester dans l'expérience (D28).
