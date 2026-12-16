//! Text heuristics of the linter, in French and English.

/// Negations that turn a question into "find the exception". English "false" is left out:
/// "true or false?" is a common, harmless stem.
const NEGATIONS: [&str; 12] = [
    "pas",
    "jamais",
    "sauf",
    "aucun",
    "aucune",
    "fausse",
    "incorrecte",
    "not",
    "never",
    "except",
    "none",
    "incorrect",
];

/// Options that refer to the other options.
const META_OPTIONS: [&str; 9] = [
    "toutes les réponses",
    "toutes ces réponses",
    "aucune des réponses",
    "aucune de ces réponses",
    "all of the above",
    "all the above",
    "none of the above",
    "all of these",
    "none of these",
];

/// Stems that do not say whether compiling or running is asked, compared without spaces.
const VAGUE_ENDINGS: [&str; 6] = [
    "quesepasse-t-il?",
    "qu'obtient-on?",
    "quelestlerésultat?",
    "whathappens?",
    "whatdoweget?",
    "whatistheresult?",
];

/// Verbs that open an instruction, in the infinitive and the imperative forms a teacher writes
/// ("Résoudre", "Calculez", "Solve"), compared in lower case without accents.
const INSTRUCTION_VERBS: [&str; 74] = [
    "resoudre",
    "resous",
    "resolvez",
    "calculer",
    "calcule",
    "calculez",
    "indiquer",
    "indique",
    "indiquez",
    "choisir",
    "choisis",
    "choisissez",
    "completer",
    "complete",
    "completez",
    "cocher",
    "coche",
    "cochez",
    "trouver",
    "trouve",
    "trouvez",
    "donner",
    "donne",
    "donnez",
    "determiner",
    "determine",
    "determinez",
    "selectionner",
    "selectionne",
    "selectionnez",
    "identifier",
    "identifie",
    "identifiez",
    "simplifier",
    "simplifie",
    "simplifiez",
    "developper",
    "developpe",
    "developpez",
    "factoriser",
    "factorise",
    "factorisez",
    "citer",
    "cite",
    "citez",
    "nommer",
    "nomme",
    "nommez",
    "preciser",
    "precise",
    "precisez",
    "associer",
    "associe",
    "associez",
    "convertir",
    "convertis",
    "convertissez",
    "estimer",
    "estime",
    "estimez",
    "solve",
    "calculate",
    "compute",
    "indicate",
    "choose",
    "pick",
    "select",
    "find",
    "give",
    "determine",
    "identify",
    "simplify",
    "name",
    "tick",
];

/// True for a sentence to complete: it ends on an ellipsis ("...is called…", "est appelé...")
/// or holds a gap to fill ("The ___ of a cell"). The options complete it: it asks as plainly as
/// a question mark.
pub fn is_sentence_to_complete(text: &str) -> bool {
    let end = text.trim_end().trim_end_matches(['*', '_', ' ', '\u{a0}']);
    end.ends_with('…') || end.ends_with("...") || text.contains("___")
}

/// True when a sentence of the text opens with an instruction verb: "Résoudre l'équation :",
/// "Calculez 3 × 4.", "Choose the right value."
pub fn gives_instruction(text: &str) -> bool {
    text.split(['.', '!', '?', '\n', ':', ';'])
        .filter_map(|sentence| sentence.split_whitespace().next())
        .map(|word| {
            word.chars()
                .filter(|c| c.is_alphabetic())
                .flat_map(char::to_lowercase)
                .map(plain_letter)
                .collect::<String>()
        })
        .any(|word| INSTRUCTION_VERBS.contains(&word.as_str()))
}

/// The letter without its accent, for the accented letters of French verbs.
fn plain_letter(c: char) -> char {
    match c {
        'à' | 'â' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' => 'o',
        'ù' | 'û' => 'u',
        'ç' => 'c',
        c => c,
    }
}

/// The sentences that end with `?`, each followed by a space. Empty when nothing is asked.
pub fn interrogative_part(text: &str) -> String {
    let mut out = String::new();
    let mut sentence = String::new();
    for c in text.chars() {
        sentence.push(c);
        if matches!(c, '.' | '!' | '?' | '\n') {
            if c == '?' {
                out.push_str(sentence.trim());
                out.push(' ');
            }
            sentence.clear();
        }
    }
    out
}

/// The first negation written in lower case only, when the part has no bold at all.
pub fn unemphasised_negation(part: &str) -> Option<&'static str> {
    if part.contains("**") {
        return None;
    }
    let lower = part.to_lowercase();
    let word = NEGATIONS.into_iter().find(|w| contains_word(&lower, w))?;
    let upper = word.to_uppercase();
    (!contains_word(part, &upper)).then_some(word)
}

pub fn is_meta_option(text: &str) -> bool {
    let lower = text.trim().to_lowercase().replace('\u{2019}', "'");
    META_OPTIONS.iter().any(|m| lower.starts_with(m))
}

pub fn is_vague_stem(part: &str) -> bool {
    let compact: String = part
        .to_lowercase()
        .replace('\u{2019}', "'")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    VAGUE_ENDINGS.iter().any(|e| compact.ends_with(e))
}

/// Case-sensitive search where the characters around the match are not letters.
pub fn contains_word(haystack: &str, word: &str) -> bool {
    haystack.match_indices(word).any(|(start, _)| {
        let before = haystack[..start].chars().next_back();
        let after = haystack[start + word.len()..].chars().next();
        !before.is_some_and(char::is_alphabetic) && !after.is_some_and(char::is_alphabetic)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrogative_part_keeps_questions_only() {
        assert_eq!(
            interrogative_part("Here is code. What does it print?\nNote."),
            "What does it print? "
        );
        assert_eq!(interrogative_part("Pick one:"), "");
    }

    #[test]
    fn an_instruction_asks_as_a_question_does() {
        assert!(gives_instruction("Résoudre l'équation suivante"));
        assert!(gives_instruction("Voici un triangle. Calculez son aire."));
        assert!(gives_instruction("Solve for x"));
        assert!(gives_instruction("COMPLÉTEZ la phrase"));
        assert!(!gives_instruction("Une équation du premier degré."));
        assert!(!gives_instruction("Bananas are yellow"));
    }

    #[test]
    fn words_need_non_letter_neighbours() {
        assert!(contains_word("ce n'est pas vrai", "pas"));
        assert!(!contains_word("il faut passer", "pas"));
        assert!(!contains_word("un compas", "pas"));
        assert!(contains_word("(pas)", "pas"));
        assert!(contains_word("Which is not true?", "not"));
        assert!(!contains_word("nothing", "not"));
    }

    #[test]
    fn negation_needs_emphasis() {
        assert_eq!(unemphasised_negation("Which is not a fruit? "), Some("not"));
        assert_eq!(unemphasised_negation("Which is NOT a fruit? "), None);
        assert_eq!(unemphasised_negation("Which is **not** a fruit? "), None);
        assert_eq!(
            unemphasised_negation("Quelle réponse est fausse ? "),
            Some("fausse")
        );
        assert_eq!(unemphasised_negation("Which is a fruit? "), None);
    }

    #[test]
    fn meta_options_in_both_languages() {
        assert!(is_meta_option("Toutes les réponses sont justes"));
        assert!(is_meta_option("Aucune de ces réponses"));
        assert!(is_meta_option("None of the above"));
        assert!(!is_meta_option("All fruit are sweet"));
    }

    #[test]
    fn vague_stems_ignore_spacing() {
        assert!(is_vague_stem("Que se passe-t-il ? "));
        assert!(is_vague_stem("Que se passe-t-il\u{202f}? "));
        assert!(is_vague_stem("What happens? "));
        assert!(!is_vague_stem("What does it print? "));
    }
}
