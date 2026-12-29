//! The request for a summary as a model on the device gets it.
//!
//! The current app has one prompt, made for a large model in the cloud. Small
//! ones answer it in the wrong language, answer the mail itself, or make up
//! what is cut off. The figures are in `docs/models.md`.

use crate::chat::{ChatMessage, Role};
use crate::summary::mail_as_text;

const RULES: &str = "Use only facts that are in the email and add nothing. \
    Leave out greetings, signatures and text that is cut off at the end. \
    Reply with the summary only, as plain text.";

// The example belongs to the instruction. As a turn of the conversation, a
// model took it for the mail itself.
const POLISH_EXAMPLE: &str = "\
Subject: Przegląd pieca
Content: Dzień dobry, serwisant przyjdzie we wtorek między 9:00 a 12:00. Prosimy przygotować dostęp do pie…
Example summary:
Serwisant przyjdzie na przegląd pieca we wtorek między 9:00 a 12:00. Trzeba przygotować dostęp do pieca.";

const ENGLISH_EXAMPLE: &str = "\
Subject: Boiler check
Content: Hello, the technician will come on Tuesday between 9 am and noon. Please make sure the boiler can be reac…
Example summary:
The technician will come for the boiler check on Tuesday between 9 am and noon. The boiler has to be reachable.";

/// Asks for Polish on a Polish mail and for English on any other, which is the
/// rule of the current app. There the model finds out the language. Here the
/// app does: a small model follows the example and not the mail.
pub fn on_device_messages(subject: &str, snippet: &str) -> Vec<ChatMessage> {
    let (language, example) = if is_polish(&format!("{subject} {snippet}")) {
        ("Polish", POLISH_EXAMPLE)
    } else {
        ("English", ENGLISH_EXAMPLE)
    };
    let system = format!(
        "You summarize emails. Write one or two short sentences in {language}. {RULES}\n\n\
         Example email:\n{example}"
    );
    vec![
        ChatMessage {
            role: Role::System,
            content: system,
        },
        ChatMessage {
            role: Role::User,
            content: mail_as_text(subject, snippet),
        },
    ]
}

/// No other language that is likely in a mailbox has these. Some are written
/// without the Polish letters, as many people type them.
const POLISH: [&str; 17] = [
    "czesc",
    "czy",
    "dla",
    "dobry",
    "dziekuje",
    "dzien",
    "jest",
    "oraz",
    "pozdrawiam",
    "prosze",
    "przez",
    "tylko",
    "wiadomosc",
    "witam",
    "zostanie",
    "zostal",
    "zostala",
];

/// Other languages have these too. They count once something is surely Polish.
const POLISH_AMONG_OTHERS: [&str; 16] = [
    "do", "i", "na", "nie", "o", "od", "po", "sie", "to", "w", "we", "z", "za", "ze", "zl", "u",
];

const ENGLISH: [&str; 24] = [
    "and", "are", "at", "for", "have", "hello", "hi", "in", "is", "of", "on", "our", "please",
    "regards", "thanks", "that", "the", "this", "to", "we", "will", "with", "you", "your",
];

fn is_polish(text: &str) -> bool {
    let (mut surely, mut maybe, mut english) = (0, 0, 0);
    for word in text.split(|c: char| !c.is_alphabetic()) {
        let word = word.to_lowercase();
        let is_in = |words: &[&str]| words.contains(&word.as_str());
        // Not ó, which Spanish has as well
        let has_polish_letter = word.contains(['ą', 'ć', 'ę', 'ł', 'ń', 'ś', 'ź', 'ż']);
        surely += usize::from(has_polish_letter || is_in(&POLISH));
        maybe += usize::from(is_in(&POLISH_AMONG_OTHERS));
        english += usize::from(is_in(&ENGLISH));
    }
    surely > 0 && surely + maybe > english
}
