# 08 — Protocole d'expérience

Question : un agent IA est-il plus rapide et plus juste en Arawn qu'en écrivant directement du Rust ?

## Conditions
- **A** : l'agent écrit du Rust, avec `cargo check`, `clippy` et les tests à disposition.
- **B** : l'agent écrit de l'Arawn, avec `arawn check`, `summary`, `holes`, les patchs et les tests.
- Même modèle, mêmes énoncés, même budget de tokens et de temps. Plusieurs essais par tâche.

## Jeu de tâches
- Exercices courts (algorithmes, parsing, structures de données).
- Petits services (CLI avec fichiers, API simple), avec des effets.
- **Tâches de modification** sur du code existant : ajouter une variante, changer une signature,
  corriger un bug. C'est là que l'édition structurée et l'exhaustivité doivent faire la différence.

## Variantes de syntaxe à comparer (décision D28)
- Arawn actuel (explicite : blocs nommés, mots-clés complets, `intent`).
- Arawn compact (mots-clés courts, sans `end nom`, sans `intent`), illisible pour un humain.
- Entrée commune : les mêmes fichiers Gherkin ; mesure finale : le rapport de développement.

## Mesures
- Compilation réussie au premier essai.
- Nombre d'itérations avant que tout passe (compilation, clippy, tests).
- Tests cachés réussis (justesse réelle).
- Tokens consommés, en entrée et en sortie, et temps total.
- Avertissements clippy sur le Rust final.
- Lisibilité du Rust final, notée par un humain en relecture à l'aveugle.
- Incidents de sécurité : effets non voulus, `unsafe`, paniques.
