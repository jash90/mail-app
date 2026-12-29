//! Names and addresses in the headers of a mail.

use crate::encoding::fix_text_encoding;
use crate::gmail::GmailMessage;
use crate::js;
use crate::mime::header;
use crate::types::Participant;

/// Reads `Name <address>` and the other ways to write a person.
pub fn parse_email_address(text: &str) -> Participant {
    let (name, email) = split_person(js::trim_end(text));
    Participant {
        name: (!name.is_empty()).then(|| fix_text_encoding(&name)),
        email: email.to_owned(),
    }
}

/// The name, which may be empty, and the address.
fn split_person(text: &str) -> (String, &str) {
    let in_brackets = text.strip_suffix('>').and_then(|it| it.rsplit_once('<'));
    if let Some((name, address)) = in_brackets {
        return (unquote(name), address);
    }
    // address (name), as cron and older mailing lists write it
    let with_comment = text.strip_suffix(')').and_then(|it| it.split_once(" ("));
    if let Some((address, name)) = with_comment
        && address.contains('@')
        && !address.contains(js::is_space)
    {
        return (name.to_owned(), address);
    }
    // Without brackets the last word is the address
    let name = text.trim_end_matches(|c| !js::is_space(c));
    let address = &text[name.len()..];
    let address = address.strip_prefix('<').unwrap_or(address);
    (unquote(name), address.strip_suffix('>').unwrap_or(address))
}

/// Takes the quotation marks off a name, and the space before the address.
fn unquote(name: &str) -> String {
    let quoted = js::trim_end(name).strip_prefix('"');
    if let Some(plain) = quoted
        .and_then(|it| it.strip_suffix('"'))
        .and_then(unescape)
    {
        return plain;
    }
    let name = name.strip_suffix(js::is_space).unwrap_or(name);
    if name.matches('"').count() == 1 {
        // The other mark got lost
        return name.trim_matches('"').to_owned();
    }
    name.to_owned()
}

/// The text between two quotation marks, or `None` when these two do not
/// belong together.
fn unescape(quoted: &str) -> Option<String> {
    let mut plain = String::with_capacity(quoted.len());
    let mut chars = quoted.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return None,
            '\\' if chars.as_str().starts_with(['"', '\\']) => plain.extend(chars.next()),
            _ => plain.push(c),
        }
    }
    Some(plain)
}

/// Reads people separated by commas.
pub fn parse_email_address_list(text: &str) -> Vec<Participant> {
    split_list(text)
        .into_iter()
        .map(js::trim)
        .filter(|it| !it.is_empty())
        .map(parse_email_address)
        .collect()
}

/// Splits at commas, but not inside quotation marks: `"Kowalski, Jan" <a@b>`.
fn split_list(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut position = 0;
    let mut may_quote = true;
    while let Some(byte) = text.as_bytes().get(position) {
        position += 1;
        if *byte == b',' {
            parts.push(&text[start..position - 1]);
            start = position;
        } else if *byte == b'"' && may_quote {
            match closing_quote(&text[position..]) {
                Some(length) => position += length,
                // Then this mark and the later ones are plain characters
                None => may_quote = false,
            }
        }
    }
    parts.push(&text[start..]);
    parts
}

/// How far it is to the end of a quoted text, the closing mark included.
fn closing_quote(text: &str) -> Option<usize> {
    let mut is_escaped = false;
    text.bytes()
        .position(|byte| {
            let closes = byte == b'"' && !is_escaped;
            is_escaped = byte == b'\\' && !is_escaped;
            closes
        })
        .map(|index| index + 1)
}

/// The senders of the messages, in the order they joined.
pub fn extract_participants(messages: &[GmailMessage]) -> Vec<Participant> {
    let mut participants: Vec<Participant> = Vec::new();
    for message in messages {
        let from = header(&message.payload.headers, "From").unwrap_or_default();
        if from.is_empty() {
            continue;
        }
        let sender = parse_email_address(from);
        let mut known = participants.iter_mut();
        match known.find(|it| it.email == sender.email) {
            // The name may have changed since
            Some(participant) => *participant = sender,
            None => participants.push(sender),
        }
    }
    participants
}
