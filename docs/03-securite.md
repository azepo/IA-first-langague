# 03 — Modèle de sécurité (inspiré de Rust)

But : un programme Arawn qui compile doit garantir **au moins** ce que garantit du Rust *safe*.
Les règles sont plus strictes que celles de Rust quand ça simplifie la tâche d'une IA.

## 1. Mémoire : ownership et emprunts

| Règle Rust | Règle Arawn |
|------------|-------------|
| Chaque valeur a un seul propriétaire | Identique |
| Déplacement implicite à l'affectation ou à l'appel | Déplacement **explicite** : `move x` à l'appel ; `own T` dans la signature |
| `&T` (plusieurs) **ou** `&mut T` (un seul) | `view T` (plusieurs) **ou** `edit T` (un seul) ; mêmes règles d'exclusivité |
| Lifetimes `'a` à écrire parfois | **Pas de lifetimes écrites**. Un emprunt renvoyé indique sa source : `returns view T from param` |
| Structures pouvant contenir des références | **Interdit en v1** : les records ne contiennent que des données possédées |
| Utilisation après déplacement : erreur | Identique, avec un diagnostic qui propose `view` ou `.clone()` |
| `Copy` / `Clone` | `copy` sur un record (seulement si tous ses champs sont copiables) ; `.clone()` toujours explicite |

Conséquence : le borrow checking d'Arawn est **intra-procédural** et beaucoup plus simple que
celui de Rust. Le borrow checker de `rustc` reste un **second filet** sur le code généré.

## 2. Pas de null, pas d'exception

- `Option[T]` et `Result[T, E]` uniquement.
- `try` propage une erreur. `unwrap` n'existe pas : `.expect("raison")` exige l'effet `panic`.

## 3. Arithmétique et conversions

- Débordement entier : **toujours contrôlé**, même en release (`overflow-checks = true`).
  Les variantes explicites restent disponibles : `wrapping_add`, `checked_add`, `saturating_add`.
- Aucune conversion implicite. `x.to_i32()` renvoie `Option[I32]`, et `x.to_i32_lossy()` doit être
  écrit explicitement.
- Division par zéro et indexation hors limites : panique, donc effet `panic`. Les variantes
  `.get(i)` et `checked_div` renvoient une `Option`.

## 4. Effets et capacités

Chaque fonction déclare ses effets. Le compilateur vérifie que les effets **utilisés** sont inclus
dans les effets **déclarés**, puis dans ceux du module (`effects allowed`) et du paquet (manifeste).

Effets v0 : `panic`, `fs.read`, `fs.write`, `net`, `env`, `time`, `random`, `process`, `spawn`, `ffi`.

- Une fonction avec `effects []` est **pure** (à part l'allocation et les pièges arithmétiques).
- Le manifeste du paquet (`arawn.toml`) liste les capacités autorisées. Un agent ne peut pas ajouter
  `net` dans un paquet qui ne l'autorise pas sans modifier le manifeste, et cette modification est
  visible en revue.

## 5. Concurrence

- Concurrence **structurée** uniquement : `scope … spawn … end scope`. Toutes les tâches se
  terminent avant la sortie du bloc ; pas de thread détaché.
- Partage entre tâches : `Shared[T]` (équivalent de `Arc`), `Lock[T]` (équivalent de `Mutex`),
  canaux `Channel[T]`.
- Les règles `Send`/`Sync` sont déduites et vérifiées. Les data races sont impossibles, comme en Rust.
- `async` : reporté après la v1.

## 6. `unsafe` et FFI

- **Pas de `unsafe` en Arawn.** Aucun agent ne peut en écrire.
- L'interopérabilité passe par des modules `extern` : des déclarations Arawn (signatures et effets)
  pour des crates Rust existantes, ou pour du Rust écrit et **relu par un humain** dans `native/`.
  C'est la seule frontière de confiance, et elle est petite et visible.

## 7. Invariants et contrats

- `invariant` dans un record : vérifié à la sortie de chaque fonction du module qui modifie le record.
- `requires` / `ensures` : vérifiés à l'exécution (en debug et en test), et utilisés pour générer
  des tests de propriétés. Une vérification statique (SMT) est une piste pour plus tard.

## 8. Déterminisme

- `Map` et `Set` sont **ordonnées** (`BTreeMap`/`BTreeSet`). La version hachée existe sous le nom
  `HashMap`, mais son itération exige d'abord un tri explicite.
- L'heure et l'aléa sont des effets (`time`, `random`), injectables dans les tests.
