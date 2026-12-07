# 10 — Entrée Gherkin, sortie rapport de développement

## Le modèle de travail

```
  HUMAIN                         AGENT IA                         HUMAIN
  ──────                         ────────                         ──────
  features/*.feature  ──────▶   écrit du code Arawn (.ara)  ──▶  rapports/<date>.md
  (Gherkin : le besoin)          + les scénarios exécutables       (+ .json pour les machines)
                                 arawn verify : compile, exécute,  = preuve que chaque
                                 vérifie, mesure                    scénario est résolu
```

- **L'humain ne lit ni n'écrit d'Arawn.** Ses seuls documents sont le Gherkin (ce qui est demandé)
  et le rapport (ce qui a été fait, avec les preuves).
- Le Rust généré sert à **exécuter** et à profiter des outils Rust (rustc, clippy, tests, miri).
  Il reste consultable pour un audit, mais sa relecture n'est plus une étape obligatoire.
- Le Gherkin est la **source de vérité**. Changer un scénario rend le code correspondant
  « non conforme » tant que l'agent ne l'a pas mis à jour.

## Entrée : fichiers Gherkin

- Emplacement : `features/*.feature`. Le français est accepté (`# language: fr`).
- Chaque scénario porte une **étiquette d'identifiant** stable : `@id:VIR-001`. Sans étiquette, le
  scénario est refusé (A0300), car renommer un titre ne doit pas casser la traçabilité.
- Les `Plan du scénario` / `Exemples` sont développés en un cas par ligne d'exemple.

Exemple : [../exemples/virement.feature](../exemples/virement.feature).

## Dans le code : le bloc `scenario`

L'agent implémente chaque scénario dans un bloc `scenario` qui reprend les étapes **mot pour mot** :

```arawn
scenario "VIR-001"
  step "Soit un compte A avec un solde de 100"
    var a = Account(id: 1, balance: 100)
  step "Et un compte B avec un solde de 0"
    var b = open(id: 2)
  step "Quand je vire 40 de A vers B"
    let outcome = transfer(from: edit a, to: edit b, amount: 40)
  step "Alors le virement est accepté"
    assert outcome.is_ok()
end scenario "VIR-001"
```

Le compilateur vérifie que :
- chaque scénario du Gherkin a exactement un bloc `scenario` (sinon A0301, scénario non implémenté) ;
- chaque `step` reprend **le même texte, dans le même ordre** que le Gherkin (sinon A0302, étape
  divergente, avec un correctif qui recopie le texte attendu) ;
- chaque étape `Alors` contient au moins un `assert` (sinon A0303, étape sans preuve) ;
- aucun bloc `scenario` ne vise un identifiant absent du Gherkin (A0304).

Les blocs `scenario` deviennent des `#[test]` dans le Rust généré.

## Justification du code (règle A0305)

Toute fonction exportée doit être **atteinte par au moins un scénario**, directement ou par appels.
Un code que rien ne justifie apparaît dans le rapport comme « code sans exigence ». Cela empêche un
agent d'ajouter des fonctionnalités que personne n'a demandées.

## Sortie : le rapport de développement

`arawn verify` produit `rapports/AAAA-MM-JJ-HHMM.md` (pour l'humain) et `.json` (même contenu,
pour les machines). Exemple : [../exemples/rapport-exemple.md](../exemples/rapport-exemple.md).

Contenu :

1. **Identification** : date, version du compilateur, empreinte (hash) des `.feature`, empreinte du
   code Arawn, agent et modèle qui ont produit le code.
2. **Verdict global** : nombre de scénarios résolus, en échec, non implémentés, divergents.
3. **Pour chaque scénario** : statut ; chaque étape avec son résultat ; assertions vérifiées ;
   fonctions exercées ; effets utilisés (ex. `fs.write`) ; contrats contrôlés pendant l'exécution.
4. **Qualité** : compilation, clippy (`-D warnings`), tests de propriétés, couverture des lignes,
   lints Arawn, absence d'`unsafe`, capacités demandées par le paquet.
5. **Écarts** : code sans exigence, `todo` restants, scénarios modifiés depuis le dernier rapport.
6. **Reproductibilité** : la commande exacte pour rejouer la vérification et obtenir le même résultat.

### Ce que « preuve » veut dire ici

Le rapport prouve que **les scénarios écrits s'exécutent avec succès** sur le code livré, et que le
code respecte les garanties du langage (sécurité mémoire, effets déclarés, contrats contrôlés à
l'exécution). Il ne prouve pas que le programme est correct dans les cas que les scénarios ne
couvrent pas : la qualité du Gherkin reste la responsabilité de celui qui l'écrit. Le rapport le
rappelle, et les tests de propriétés et la couverture aident à repérer ce qui manque.

### Intégrité

Le rapport inclut les empreintes de toutes ses entrées. Relancer `arawn verify` sur les mêmes
fichiers doit donner le même verdict ; sinon le rapport est invalide. Une signature du rapport est
une piste pour plus tard.
