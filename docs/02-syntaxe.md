# 02 — Syntaxe d'Arawn (v0)

Référence formelle : [../spec/grammaire-v0.ebnf](../spec/grammaire-v0.ebnf).
Exemple complet : [../exemples/banque.ara](../exemples/banque.ara).

## Règles lexicales

- Encodage UTF-8 ; identifiants en **ASCII uniquement**.
- **La casse est imposée par le lexer**, ce qui sert à lever les ambiguïtés :
  - `snake_case` : variables, fonctions, champs, modules ;
  - `PascalCase` : types, variantes, interfaces ;
  - `UPPER_SNAKE` : constantes.
- Les instructions se terminent par un **retour à la ligne** ; pas de `;`. Une expression ne
  continue sur plusieurs lignes qu'à l'intérieur de `( )` ou `[ ]`.
- L'indentation n'a **pas** de sens (le formateur l'impose quand même : 2 espaces).
- Commentaires : `-- texte` jusqu'à la fin de la ligne. La documentation passe par `intent`.
- Littéraux : `42`, `1_000`, `0xFF`, `3.14`, `"texte"` (échappements `\n \t \" \\ \u{…}`), `true`, `false`.

## Structure d'un fichier

Un fichier = un module. L'en-tête déclare tout ce qui entre et sort du module.

```arawn
module bank.account
intent "Comptes bancaires dont le solde n'est jamais négatif."
exports [Account, TransferError, transfer]
import std.collections.{Map}
effects allowed []
```

- `exports` est la **seule** source de visibilité (pas de `pub`).
- `import` liste explicitement les noms ; pas d'import global (`*`).
- `effects allowed` borne les effets de toutes les fonctions du module.

## Types

```arawn
type Account = record
  intent "Un compte identifié, avec un solde en centimes."
  id: U64
  balance: I64
  invariant balance >= 0
end type Account

type TransferError = choice
  intent "Raisons pour lesquelles un virement est refusé."
  Insufficient(missing: I64)
  SameAccount
end type TransferError
```

- `record` : structure aux champs **nommés** ; `choice` : enum algébrique.
- **Pas de tuples** ni de champs positionnels : tout est nommé.
- Types de base : `I8…I64`, `U8…U64`, `F64`, `Bool`, `Char`, `Text` (chaîne possédée), `Unit`.
- Types standards : `List[T]`, `Map[K, V]` (ordonnée), `Set[T]`, `Option[T]`, `Result[T, E]`.
- Les génériques s'écrivent entre **crochets** `[T]`, ce qui évite toute confusion avec `<` et `>`.
- Un champ d'un record exporté est **lisible** hors du module mais **modifiable** seulement
  dedans : les invariants restent sous le contrôle du module.

## Fonctions

```arawn
fn transfer
  intent "Débite from et crédite to du montant amount."
  param from: edit Account
  param to: edit Account
  param amount: I64
  returns Result[Unit, TransferError]
  effects []
  requires amount > 0
  ensures result.is_ok() implies old(from.balance) + old(to.balance) == from.balance + to.balance
do
  if from.id == to.id then
    return err(TransferError.SameAccount)
  end if
  if from.balance < amount then
    return err(TransferError.Insufficient(missing: amount - from.balance))
  end if
  set from.balance = from.balance - amount
  set to.balance = to.balance + amount
  return ok(unit)
end fn transfer
```

- L'ordre de l'en-tête est **fixe** : `intent`, `param`*, `returns`, `effects`, `requires`*, `ensures`*.
  Dans un `implement`, l'`intent` est hérité de l'interface et peut être omis.
- `returns` et `effects` sont **obligatoires** (`returns Unit`, `effects []`).
- Modes de passage d'un paramètre :
  - `own T` : la fonction reçoit la propriété (déplacement) ;
  - `view T` : emprunt partagé, en lecture seule ;
  - `edit T` : emprunt exclusif, modifiable ;
  - sans mode : seulement pour les types **copiables** (nombres, `Bool`, `Char`, records `copy`).
- Retourner un emprunt exige de dire de quel paramètre il provient :
  `returns view Text from name`.
- `return` explicite obligatoire, sauf pour une fonction qui renvoie `Unit`.

## Appels

```arawn
let result = transfer(from: edit a, to: edit b, amount: 40)
```

- Arguments **nommés** obligatoires dès qu'il y a plus d'un paramètre.
- Le mode est **répété à l'appel** : `move x`, `view x`, `edit x`. Rien pour les types copiables.
- Méthodes : `a.deposit(amount: 5)` ; le mode du receveur (`self`) est le seul à être déduit.

## Variables et mutation

```arawn
let total = 0            -- immuable
var count = 0            -- mutable
set count = count + 1    -- toute mutation passe par `set`
```

- Pas de masquage : un nom déjà défini dans une portée englobante ne peut pas être redéfini.
- `set` rend chaque mutation repérable par une simple recherche.

## Contrôle

```arawn
if x > 0 then
  ...
elif x == 0 then
  ...
else
  ...
end if

match outcome
  case ok(value) then
    ...
  case err(TransferError.SameAccount) then
    ...
  case err(TransferError.Insufficient(missing: m)) then
    ...
end match

for item in view items do ... end for
while running do ... end while
loop ... end loop          -- avec break / continue
```

- `if` et `match` peuvent produire une valeur : chaque branche se termine alors par `yield expr`.
  ```arawn
  let label = if n > 0 then
    yield "positif"
  else
    yield "négatif ou nul"
  end if
  ```
- Le joker `_` est interdit dans un `match` sur un type du paquet : il faut lister chaque cas.

## Erreurs

- Pas d'exception ni de null : on utilise `Result[T, E]` et `Option[T]`.
- Propagation avec `try` (l'équivalent visible du `?` de Rust) : `let n = try parse(text: view s)`.
- `panic("...")` exige l'effet `panic`.

## Opérateurs

| Priorité (forte → faible) | Opérateurs |
|---|---|
| 1 | `.champ`, `.methode(...)`, `[index]`, appel `(...)` |
| 2 | `-x`, `try`, `view` / `edit` / `move` |
| 3 | `*` `/` `%` |
| 4 | `+` `-` |
| 5 | `==` `!=` `<` `<=` `>` `>=` (non associatifs : `a < b < c` est refusé) |
| 6 | `not` |
| 7 | `and` |
| 8 | `or` |
| 9 | `implies` (contrats uniquement) |

Mélanger `and` et `or` sans parenthèses est **refusé** : pas de priorité implicite à deviner.

## Interfaces (équivalent des traits)

```arawn
interface Describe
  intent "Produit une description lisible."
  fn describe
    intent "Renvoie une description courte, sur une ligne."
    param self: view
    returns Text
    effects []
  end fn describe
end interface Describe

implement Describe for Account
  fn describe
    param self: view
    returns Text
    effects []
  do
    return "compte " + self.id.to_text()
  end fn describe
end implement Describe
```

Les génériques sont bornés ainsi : `fn largest[T: Ord & Copy]`.

## Spécification exécutable

```arawn
example transfer_moves_money
  var a = Account(id: 1, balance: 100)
  var b = Account(id: 2, balance: 0)
  assert transfer(from: edit a, to: edit b, amount: 40).is_ok()
  assert a.balance == 60
end example transfer_moves_money

property transfer_preserves_total
  for_all x: I64, y: I64, amount: I64 where x >= 0 and y >= 0 and amount > 0
  ...
end property transfer_preserves_total
```

- `example` : test unitaire, qui sert aussi de documentation.
- `test` : test unitaire non documentaire.
- `property` : test de propriété (généré avec `proptest`).

## Trous typés

```arawn
return todo("calculer les intérêts")
```

Le code compile en mode `check`. Le compilateur renvoie, pour chaque trou, le type attendu, les
variables disponibles et les fonctions compatibles. La génération Rust finale refuse les `todo`.
