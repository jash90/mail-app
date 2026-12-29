//! The request for a summary and what is kept of the answer.

use crate::chat::{ChatMessage, Role};

/// The longest summary, in characters.
pub const SUMMARY_LIMIT: usize = 500;

/// What a cut has to leave. A list has no sentence ends but for one in its
/// heading, and everything after that would be lost.
const LEAST: usize = SUMMARY_LIMIT / 2;

const INSTRUCTION: &str = "Summarize the email in max 500 characters. \
    If the email is in Polish, summarize in Polish. Otherwise summarize in English. \
    Be concise and informative.";

/// What `summarizeEmail` of the TypeScript app sends.
pub fn summary_messages(subject: &str, snippet: &str) -> Vec<ChatMessage> {
    vec![
        ChatMessage {
            role: Role::System,
            content: INSTRUCTION.to_owned(),
        },
        ChatMessage {
            role: Role::User,
            content: mail_as_text(subject, snippet),
        },
    ]
}

/// What a model gets to see of a mail.
pub(crate) fn mail_as_text(subject: &str, snippet: &str) -> String {
    let lines: Vec<String> = [("Subject", subject), ("Content", snippet)]
        .iter()
        .filter(|(_, text)| !text.is_empty())
        .map(|(label, text)| format!("{label}: {text}"))
        .collect();
    lines.join("\n")
}

/// The part of an answer that is worth showing: no thoughts, and whole
/// sentences within the limit. `None` when nothing is left.
pub fn clean_summary(raw: &str) -> Option<String> {
    let text = without_thoughts(raw);
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let place_of = |character| text.char_indices().nth(character).map(|(at, _)| at);
    let (Some(least), Some(limit)) = (place_of(LEAST), place_of(SUMMARY_LIMIT)) else {
        return Some(text.to_owned());
    };
    let summary = match last_sentence_end(text, limit) {
        Some(end) if end >= least => text[..end].to_owned(),
        _ => cut_after_a_word(text, least),
    };
    Some(summary)
}

const THOUGHT_START: &str = "<think>";
const THOUGHT_END: &str = "</think>";

fn without_thoughts(raw: &str) -> String {
    let mut text = raw.to_owned();
    while let Some(end) = text.find(THOUGHT_END) {
        // Without a start, the prompt has opened the block
        let start = text[..end].find(THOUGHT_START).unwrap_or(0);
        text.replace_range(start..end + THOUGHT_END.len(), "");
    }
    // Without an end, the model ran out of tokens while thinking
    if let Some(start) = text.find(THOUGHT_START) {
        text.truncate(start);
    }
    text
}

/// The end of the last sentence that ends at `limit` or before it.
fn last_sentence_end(text: &str, limit: usize) -> Option<usize> {
    let marks = text[..limit].rmatch_indices(['.', '!', '?', '…']);
    marks.into_iter().find_map(|(at, mark)| {
        let rest = text[at + mark.len()..].trim_start_matches(CLOSING);
        let end = text.len() - rest.len();
        let is_last = rest.is_empty() || rest.starts_with(char::is_whitespace);
        let goes_on = match mark {
            "." => is_abbreviation(&text[..at]) || starts_small(rest),
            "…" => starts_small(rest),
            _ => false,
        };
        (end <= limit && is_last && !goes_on).then_some(end)
    })
}

/// What may follow the mark that ends a sentence.
const CLOSING: [char; 11] = ['.', '!', '?', '…', '"', '\'', '”', '’', '»', ')', ']'];

fn starts_small(text: &str) -> bool {
    text.trim_start().starts_with(char::is_lowercase)
}

/// Words that are written with a point in the middle of a sentence.
const ABBREVIATIONS: [&str; 43] = [
    "al", "art", "dn", "dr", "e.g", "godz", "hab", "i.e", "im", "inż", "ks", "lek", "lok", "m.in",
    "maks", "mgr", "min", "mr", "mrs", "ms", "no", "np", "nr", "ok", "os", "pkt", "pl", "pok",
    "poz", "prof", "pt", "sp", "st", "str", "św", "tel", "tj", "tzn", "tzw", "ul", "ust", "vs",
    "wew",
];

/// Whether the point after the text belongs to an abbreviation, an initial or
/// the number of a list.
fn is_abbreviation(text: &str) -> bool {
    let start = text.rfind(|c: char| c.is_whitespace() || "(\"„".contains(c));
    let word = text[start.unwrap_or(0)..].trim_start_matches(|c: char| !c.is_alphanumeric());
    let is_number = word.len() <= 2 && word.bytes().all(|it| it.is_ascii_digit());
    is_number || word.chars().count() == 1 || ABBREVIATIONS.contains(&word.to_lowercase().as_str())
}

/// The words that fit into the limit together with an ellipsis.
fn cut_after_a_word(text: &str, least: usize) -> String {
    let room = text.char_indices().nth(SUMMARY_LIMIT - 1);
    let (head, rest) = text.split_at(room.map_or(text.len(), |(at, _)| at));
    let is_whole = rest.starts_with(char::is_whitespace);
    let last_space = head.rfind(char::is_whitespace).filter(|at| *at >= least);
    // One endless word is cut where it is
    let end = last_space.filter(|_| !is_whole).unwrap_or(head.len());
    let words = head[..end].trim_end_matches(|c: char| c.is_whitespace() || ",;:–-(".contains(c));
    format!("{words}…")
}
