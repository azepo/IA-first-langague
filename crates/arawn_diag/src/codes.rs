//! Registre des codes de diagnostic. Un code ne change jamais de sens.
//! Plages : A0001–A0099 lexer, A0100–A0199 parser, A0300–A0399 scénarios Gherkin
//! (à venir, voir docs/10-gherkin-et-rapports.md).

pub const UNEXPECTED_CHAR: &str = "A0001";
pub const UNTERMINATED_TEXT: &str = "A0002";
pub const INVALID_ESCAPE: &str = "A0003";
pub const NON_ASCII_IDENT: &str = "A0004";
pub const WRONG_CASE: &str = "A0005";
pub const NUMBER_SUFFIX: &str = "A0006";
pub const MALFORMED_NUMBER: &str = "A0007";
pub const FOREIGN_SYNTAX: &str = "A0008";

/// Explication longue d'un code, pour `arawn explain`.
pub fn explain(code: &str) -> Option<&'static str> {
    Some(match code {
        UNEXPECTED_CHAR => {
            "A0001 — caractère inattendu.\n\
             Ce caractère ne fait partie d'aucun jeton Arawn (hors chaînes et commentaires).\n\
             Supprimer le caractère, ou le placer dans une chaîne \"...\"."
        }
        UNTERMINATED_TEXT => {
            "A0002 — chaîne non terminée.\n\
             Une chaîne doit se fermer par \" sur la même ligne. Pour un retour à la ligne\n\
             dans le texte, écrire \\n.\n\
             Avant : let s = \"bonjour\n\
             Après : let s = \"bonjour\""
        }
        INVALID_ESCAPE => {
            "A0003 — échappement invalide.\n\
             Échappements valides : \\n \\t \\r \\0 \\\" \\\\ et \\u{XXXX} (1 à 6 chiffres hexadécimaux,\n\
             code Unicode valide).\n\
             Avant : \"c:\\dossier\"\n\
             Après : \"c:\\\\dossier\""
        }
        NON_ASCII_IDENT => {
            "A0004 — identifiant non ASCII.\n\
             Les identifiants n'utilisent que a-z, A-Z, 0-9 et _. Les accents et autres\n\
             alphabets sont permis dans les chaînes et les commentaires seulement.\n\
             Avant : let durée = 3\n\
             Après : let duree = 3"
        }
        WRONG_CASE => {
            "A0005 — casse incorrecte.\n\
             La casse est imposée :\n\
             - snake_case : variables, fonctions, champs, modules (ex. account_id) ;\n\
             - PascalCase : types, variantes, interfaces (ex. TransferError) ;\n\
             - UPPER_SNAKE : constantes (ex. MAX_SIZE).\n\
             Pas de _ en tête, en fin, ni doublé.\n\
             Avant : let accountId = 1\n\
             Après : let account_id = 1"
        }
        NUMBER_SUFFIX => {
            "A0006 — suffixe numérique interdit.\n\
             Un nombre ne porte pas de suffixe de type. Le type se donne par annotation.\n\
             Avant : let x = 10u32\n\
             Après : let x: U32 = 10"
        }
        MALFORMED_NUMBER => {
            "A0007 — nombre mal formé.\n\
             Le séparateur _ doit se trouver entre deux chiffres, et 0x / 0b doivent être\n\
             suivis d'au moins un chiffre.\n\
             Avant : 1__000_   0x_FF\n\
             Après : 1_000     0xFF"
        }
        FOREIGN_SYNTAX => {
            "A0008 — syntaxe d'un autre langage.\n\
             Le symbole vient d'un autre langage (Rust, C, Python…) et n'existe pas en Arawn.\n\
             Équivalents : && → and   || → or   ! → not   x? → try x   ; → (rien)\n\
             -> → returns (dans l'en-tête)   => → then   :: → .   // → --\n\
             x += 1 → set x = x + 1"
        }
        _ => return None,
    })
}
