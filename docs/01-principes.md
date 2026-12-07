# 01 — Principes de conception IA-first

Le lecteur et l'auteur du code Arawn sont des LLM. Leurs faiblesses connues guident chaque choix :

| Faiblesse d'un LLM | Réponse d'Arawn |
|--------------------|-----------------|
| Perd la correspondance des `}` dans les blocs longs ou imbriqués | Blocs fermés par un mot-clé nommé : `end fn transfer`, `end if` |
| Confond l'ordre des arguments | Arguments **nommés obligatoires** dès qu'il y a plus d'un paramètre |
| N'a pas tout le projet dans son contexte | En-têtes **auto-suffisants** : signature, effets, contrats et intention visibles sans lire le corps |
| Se trompe sur les lifetimes et les emprunts | Modes de passage en mots-clés (`own` / `view` / `edit`), écrits **aux deux bouts** (déclaration et appel) ; pas de références dans les structures en v1 |
| Génère plusieurs styles pour la même chose | **Forme canonique unique** : le formateur fait partie de la spécification |
| Corrige mal à partir d'erreurs en texte libre | **Diagnostics JSON** avec code stable et correctif applicable |
| Casse du code en appliquant un diff textuel | **Patchs structurés** adressés par le chemin qualifié de l'élément |
| Oublie de traiter un nouveau cas | `match` exhaustif, **joker `_` interdit** sur les types du paquet |
| Effets de bord cachés | **Effets déclarés** dans la signature et **capacités** limitées par paquet |
| Hallucine l'intention du code existant | **`intent` obligatoire** sur chaque élément |
| Génère tout d'un coup, même ce qu'il ne sait pas encore | **Trous typés `todo`** : le compilateur indique le type attendu et ce qui est disponible |
| Symboles rares mal tokenisés ou ambigus | Mots-clés anglais courants (`and`, `or`, `not`, `implies`, `try`) plutôt que `&&`, `?`, `'a` |

## Les principes

- **P1 — Explicite avant concis.** On accepte plus de tokens si cela supprime une ambiguïté.
- **P2 — Raisonnement local.** Pour comprendre un élément, il suffit de lire sa signature et
  celles qu'il appelle. Pas d'inférence de type au-delà d'un corps de fonction, pas d'import global,
  pas de conversion implicite.
- **P3 — Une seule façon de faire.** Pas d'alias de syntaxe, pas de sucre optionnel.
- **P4 — Tout est adressable.** Chaque élément a un chemin qualifié unique (`bank.account.transfer`).
  Pas de surcharge ni de masquage de variables (shadowing).
- **P5 — Sécurité de Rust par défaut.** Voir [03-securite.md](03-securite.md).
- **P6 — La spécification vit dans le code.** Intention, contrats, exemples et propriétés sont
  écrits à côté de ce qu'ils décrivent.
- **P7 — Boucle machine.** Toute sortie de l'outil (erreurs, résumés, trous) est structurée et
  pensée pour être relue par un agent.
- **P8 — L'humain parle Gherkin, pas Arawn.** L'humain fournit des scénarios Gherkin et reçoit un
  rapport de développement qui prouve leur résolution (voir [10-gherkin-et-rapports.md](10-gherkin-et-rapports.md)).
  La lisibilité humaine de l'Arawn n'est **jamais** un critère.
- **P11 — Optimiser pour l'IA ≠ compresser.** Un LLM est plus fiable sur une structure explicite et
  régulière que sur un texte ultra-compact. On ne raccourcit la syntaxe que si l'expérience
  ([08-experience.md](08-experience.md)) montre un gain de tokens **sans** perte de justesse.
- **P12 — Tout code est justifié par un scénario.** Un code qu'aucun scénario n'atteint est signalé.
- **P9 — Petites unités.** Limites de taille par fonction (lint) : un agent travaille mieux sur
  des éléments courts et indépendants.
- **P10 — Déterminisme par défaut.** Même entrée, même sortie : collections ordonnées, temps et
  aléa traités comme des effets.
