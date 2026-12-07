<!-- Exemple illustratif : rapport tel que « arawn verify » devra le produire. Données fictives. -->

# Rapport de développement — Virement entre deux comptes

| | |
|---|---|
| Date | 2026-12-07 21:40 |
| Compilateur | arawn 0.1.0 (édition 2027) |
| Gherkin | `exemples/virement.feature` — empreinte `sha256:3f9a…c21e` |
| Code | 1 module, 3 fonctions — empreinte `sha256:a71b…09d4` |
| Produit par | agent : Claude Code · modèle : claude-opus-5-5 |

## Verdict : ✅ 3 / 3 scénarios résolus

| Id | Scénario | Statut | Étapes | Assertions |
|----|----------|--------|--------|------------|
| VIR-001 | Virement accepté | ✅ résolu | 6/6 | 3 |
| VIR-002 | Virement refusé pour solde insuffisant | ✅ résolu | 5/5 | 2 |
| VIR-003 | Virement vers le même compte refusé | ✅ résolu | 3/3 | 1 |

## Détail

### VIR-001 — Virement accepté ✅
| Étape | Résultat |
|-------|----------|
| Soit un compte A avec un solde de 100 | ✅ |
| Et un compte B avec un solde de 0 | ✅ |
| Quand je vire 40 de A vers B | ✅ |
| Alors le virement est accepté | ✅ `outcome.is_ok()` |
| Et le solde de A est 60 | ✅ `a.balance == 60` |
| Et le solde de B est 40 | ✅ `b.balance == 40` |

- Fonctions exercées : `bank.account.open`, `bank.account.transfer`
- Effets utilisés : aucun (code pur)
- Contrats contrôlés : `transfer.requires` ×1, `transfer.ensures` ×1, `Account.invariant` ×2

*(VIR-002 et VIR-003 : même présentation.)*

## Qualité

| Contrôle | Résultat |
|----------|----------|
| Compilation Arawn | ✅ 0 erreur, 0 avertissement |
| Rust généré : rustc + clippy `-D warnings` | ✅ |
| Tests de propriétés | ✅ 1 propriété, 256 cas |
| Couverture des lignes | 100 % (24/24) |
| `unsafe` | aucun (interdit par le langage) |
| Capacités demandées par le paquet | aucune |

## Écarts
- Code sans exigence : aucun
- `todo` restants : aucun
- Scénarios modifiés depuis le dernier rapport : aucun

## Limites de cette preuve
Ce rapport atteste que les 3 scénarios s'exécutent avec succès et que le code respecte les
garanties d'Arawn. Il ne couvre pas les comportements absents du Gherkin (ex. plafond de virement,
devises).

## Reproduire
```
arawn verify --features exemples/virement.feature --expect sha256:a71b…09d4
```
