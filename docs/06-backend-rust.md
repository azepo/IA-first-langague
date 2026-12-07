# 06 — Back-end Rust

Le Rust généré sert à l'**exécution** et aux **contrôles qualité** (rustc, clippy, tests, miri),
dont les résultats alimentent le rapport de développement. Il reste formaté et consultable pour un
audit, mais l'humain n'a plus à le relire (décision D25). On ne le modifie jamais à la main.

## Correspondances principales

| Arawn | Rust généré |
|-------|-------------|
| `module a.b` | `mod a { mod b { … } }` (un fichier `.rs` par module) |
| `exports [X]` | `pub` sur X, `pub(crate)` ou privé ailleurs |
| `intent "..."` | `/// ...` |
| `type X = record … end type X` | `pub struct X { … }` + `#[derive(Debug, Clone, PartialEq)]` selon le besoin |
| champ lisible hors module | champ privé + accesseur `pub fn champ(&self) -> &T` |
| `type X = choice` | `pub enum X` |
| `param p: own T` / `view T` / `edit T` | `p: T` / `p: &T` / `p: &mut T` |
| `returns view T from p` | `fn f<'a>(p: &'a …) -> &'a T` |
| `move x` / `view x` / `edit x` à l'appel | `x` / `&x` / `&mut x` |
| arguments nommés | arguments positionnels, dans l'ordre de la déclaration |
| `var` / `set` | `let mut` / affectation |
| `try e` | `e?` |
| `if … yield` | `if` en expression |
| `Map`, `Set`, `List` | `BTreeMap`, `BTreeSet`, `Vec` |
| `Shared`, `Lock`, `Channel` | `Arc`, `Mutex`, `std::sync::mpsc` |
| `scope … spawn` | `std::thread::scope` |
| `requires` / `ensures` / `invariant` | `debug_assert!` en entrée et en sortie, `old()` capturé avant le corps |
| `example` / `test` | `#[test]` dans `mod tests` ; les examples aussi en doc-tests |
| `property` | `proptest!` |
| `scenario "ID"` + `step` | `#[test] fn scenario_id()`, avec un marqueur par étape pour le rapport |
| `effects [...]` | commentaire `/// Effets : …` (la vérification est faite par Arawn) |
| `extern` | `use` de la crate Rust correspondante |

## Paramètres du crate généré

- `#![forbid(unsafe_code)]` à la racine.
- `overflow-checks = true` dans tous les profils.
- `clippy` lancé avec `-D warnings` dans la boucle de vérification.

## Source map

- Chaque nœud Rust émis garde la position Arawn d'origine (fichier `.ara.map` en JSON).
- Les diagnostics JSON de `rustc`, `clippy` et des tests sont ramenés vers le `.ara`. Un échec
  d'assertion de contrat indique le `requires` ou `ensures` en cause.
- Une erreur `rustc` qu'Arawn aurait dû détecter avant est un **bug du compilateur Arawn** : on
  l'enregistre comme test de non-régression.
