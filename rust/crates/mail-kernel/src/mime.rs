//! Reads the parts of a message and writes a message to send.

use crate::encoding::{base64_decode, base64_encode, base64_url_encode};
use crate::gmail::{Header, Payload};
use crate::html::escape;
use crate::types::{Attachment, Body, ComposeMail, Participant};

/// The value of the first header with this name.
pub fn header<'a>(headers: &'a [Header], name: &str) -> Option<&'a str> {
    let found = headers.iter().find(|it| it.name.eq_ignore_ascii_case(name));
    found.map(|it| it.value.as_str())
}

/// The text and the HTML of a message. The first part of each kind that is not
/// empty wins.
pub fn extract_body(payload: &Payload) -> Body {
    let mut body = Body::default();
    collect_body(payload, &mut body);
    body
}

fn collect_body(part: &Payload, body: &mut Body) {
    let target = match part.mime_type.as_str() {
        "text/plain" => Some(&mut body.text),
        "text/html" => Some(&mut body.html),
        _ => None,
    };
    if let (Some(target), Some(data)) = (target, &part.body.data)
        && target.is_empty()
    {
        *target = base64_decode(data);
    }
    for part in &part.parts {
        collect_body(part, body);
    }
}

/// The files that come with a message, their content left on the server.
pub fn extract_attachments(message_id: &str, payload: &Payload) -> Vec<Attachment> {
    let mut attachments = Vec::new();
    collect_attachments(message_id, payload, &mut attachments);
    attachments
}

fn collect_attachments(message_id: &str, part: &Payload, attachments: &mut Vec<Attachment>) {
    let id = part.body.attachment_id.as_deref().unwrap_or_default();
    if !id.is_empty() && !part.filename.is_empty() {
        let disposition = header(&part.headers, "Content-Disposition").unwrap_or_default();
        let kind = disposition.split(';').next().unwrap_or_default();
        attachments.push(Attachment {
            id: id.to_owned(),
            message_id: message_id.to_owned(),
            filename: part.filename.clone(),
            mime_type: part.mime_type.clone(),
            size: part.body.size,
            content_id: header(&part.headers, "Content-ID").map(str::to_owned),
            is_inline: kind.trim().eq_ignore_ascii_case("inline"),
        });
    }
    for part in &part.parts {
        collect_attachments(message_id, part, attachments);
    }
}

/// The message in the form that the Gmail API sends: RFC 5322 in URL-safe
/// base64. `now_ms` makes the boundary of the parts.
pub fn create_raw_email(mail: &ComposeMail, now_ms: i64) -> String {
    let boundary = format!("----=_Part_{now_ms}");
    let has_files = !mail.attachments.is_empty();
    let mut raw = String::new();

    push_header(&mut raw, "To", &people(&mail.to));
    if let Some(from) = &mail.from {
        push_header(&mut raw, "From", &person(from));
    }
    for (name, copies) in [("Cc", &mail.cc), ("Bcc", &mail.bcc)] {
        if !copies.is_empty() {
            push_header(&mut raw, name, &people(copies));
        }
    }
    push_header(&mut raw, "Subject", &mail.subject);
    if let Some(id) = mail.in_reply_to.as_deref().filter(|it| !it.is_empty()) {
        push_header(&mut raw, "In-Reply-To", id);
        push_header(&mut raw, "References", id);
    }
    push_header(&mut raw, "MIME-Version", "1.0");
    if has_files {
        let kind = format!("multipart/mixed; boundary=\"{boundary}\"");
        push_header(&mut raw, "Content-Type", &kind);
        raw += &format!("\r\n--{boundary}\r\n");
    }

    push_header(&mut raw, "Content-Type", "text/html; charset=UTF-8");
    push_header(&mut raw, "Content-Transfer-Encoding", "base64");
    let html = mail.body_html.clone().filter(|it| !it.is_empty());
    let html = html.unwrap_or_else(|| escape(&mail.body).replace('\n', "<br>"));
    raw += "\r\n";
    raw += &base64_encode(&html);

    for file in &mail.attachments {
        let name = quote(&file.filename);
        raw += &format!("\r\n--{boundary}\r\n");
        let kind = format!("{}; name={name}", file.mime_type);
        push_header(&mut raw, "Content-Type", &kind);
        let disposition = format!("attachment; filename={name}");
        push_header(&mut raw, "Content-Disposition", &disposition);
        push_header(&mut raw, "Content-Transfer-Encoding", "base64");
        raw += "\r\n";
        raw += &file.content;
    }
    if has_files {
        raw += &format!("\r\n--{boundary}--");
    }
    base64_url_encode(&raw)
}

/// A line break in the value would start a header of its own.
fn push_header(raw: &mut String, name: &str, value: &str) {
    let lines = value.split(['\r', '\n']).filter(|it| !it.is_empty());
    let value = lines.collect::<Vec<_>>().join(" ");
    *raw += &format!("{name}: {value}\r\n");
}

fn people(people: &[Participant]) -> String {
    people.iter().map(person).collect::<Vec<_>>().join(", ")
}

fn person(person: &Participant) -> String {
    match person.name.as_deref() {
        Some(name) if !name.is_empty() => format!("{} <{}>", quote(name), person.email),
        _ => person.email.clone(),
    }
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
