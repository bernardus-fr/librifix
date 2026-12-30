//! Le sujet de chaque doute, et ses réponses possibles (SIG-8).
//!
//! Tout est ici, pour être relu d'un coup. Les phrases sont dans `lang/` : `answer-` suivi de
//! la réponse, et `fix-` suivi du doute, pour ce que l'utilisateur peut corriger lui-même.

use librifix_contrat::signalement::{Signalement, Sujet};

/// Donne à chaque doute son sujet et ses réponses.
pub fn completer(signalements: Vec<Signalement>) -> Vec<Signalement> {
    let completer = |signalement: Signalement| {
        // Une simple information n'est pas dans la table.
        match decrire(&signalement.code) {
            Some((sujet, reponses)) => signalement.sur_le_sujet(sujet, reponses),
            None => signalement,
        }
    };
    signalements.into_iter().map(completer).collect()
}

/// Décrit un doute. La première réponse est celle de la lecture provisoire, s'il y en a une.
fn decrire(code: &str) -> Option<(Sujet, &'static [&'static str])> {
    use Sujet::{Manque, Notes, Structure, Texte};
    Some(match code {
        "missing-image" => (Manque, &["keep-as-text", "remove-line"]),
        "missing-number" => (Manque, &["nothing-missing"]),
        "contents-part-missing" => (Manque, &["continue-without"]),
        "unknown-in-order" => (Manque, &["continue-without"]),
        "xhtml-not-read" => (Manque, &["continue-without"]),
        "empty-text" => (Manque, &["keep-empty", "leave-out"]),
        "no-text" => (Manque, &[]),

        "unknown-text" => (Structure, &["choose-part", "leave-out"]),
        "duplicate-part" => (Structure, &["use-this", "use-other"]),
        "duplicate-part-in-folders" => (Structure, &["are-divisions", "use-this", "use-other"]),
        "duplicate-chapter" => (Structure, &["two-chapters", "same-chapter"]),
        "duplicate-contents" => (Structure, &["use-other", "use-this"]),
        "division-without-folder" => (Structure, &["choose-chapters", "leave-out"]),
        "division-order-unknown" => (Structure, &["keep-place", "choose-place"]),
        "chapter-order-unknown" => (Structure, &["keep-place", "choose-place"]),
        "chapters-outside-divisions" => (Structure, &["keep-place", "choose-place"]),
        "not-in-order" => (Structure, &["keep-place", "choose-place"]),
        "chapter-in-text" => (Structure, &["keep-as-text", "is-chapter"]),
        "chapter-list" => (Structure, &["keep-as-text", "are-chapters"]),
        "part-name-in-text" => (Structure, &["keep-as-text", "is-part"]),
        "contents-other-folder" => (Structure, &["follow-files", "follow-contents"]),
        "contents-outside-division" => (Structure, &["follow-files", "follow-contents"]),
        "contents-division-unused" => (Structure, &["follow-files", "follow-contents"]),
        "contents-order-differs" => (Structure, &["follow-contents", "follow-files"]),
        "contents-title-differs" => (Structure, &["title-from-text", "title-from-contents"]),
        "contents-line-unknown" => (Structure, &["ignore-line"]),
        "empty-division" => (Structure, &["ignore-line"]),
        "maybe-division" => (Structure, &["ignore-line", "is-division"]),
        "maybe-division-folder" => (Structure, &["is-storage", "is-division"]),
        "not-in-contents" => (Structure, &["on-purpose"]),

        "ambiguous-notes" => (Notes, &["choose-part", "leave-out"]),
        "notes-not-shared" => (Notes, &["choose-part", "leave-out"]),
        "notes-section-unknown" => (Notes, &["choose-part", "leave-out"]),
        "notes-without-text" => (Notes, &["choose-part", "leave-out"]),
        "no-note-found" => (Notes, &["leave-out"]),
        "duplicate-notes" => (Notes, &["use-this", "use-other"]),
        "duplicate-note" => (Notes, &["reading-is-right"]),
        "notes-shared-by-order" => (Notes, &["reading-is-right"]),
        "shared-note-copied" => (Notes, &["reading-is-right"]),
        "end-notes-guessed" => (Notes, &["are-notes", "keep-as-text"]),
        "end-notes-ignored" => (Notes, &["keep-as-text", "are-notes"]),
        "maybe-end-notes" => (Notes, &["keep-as-text", "are-notes"]),
        "text-after-notes" => (Notes, &["in-the-note", "out-of-notes"]),
        "text-before-notes" => (Notes, &["reading-is-right"]),
        "early-reference" => (Notes, &["keep-as-text", "is-reference"]),
        "repeated-reference" => (Notes, &["is-reference", "keep-as-text"]),
        "unreferenced-note" => (Notes, &["keep-note", "remove-note"]),

        "guessed-subheading" => (Texte, &["is-heading", "is-paragraph"]),
        "contents-level-differs" => (Texte, &["level-from-text", "level-from-contents"]),
        "contents-title-missing" => (Texte, &["ignore-line"]),
        "habit-irregular" => (Texte, &["reading-is-right"]),
        _ => return None,
    })
}
