use mail_kernel::gmail::GmailMessage;
use mail_kernel::transform::parse_message;
use serde_json::{Value, json};

/// The message of the cases below: it has a sender and little else.
fn from_jan(snippet: &str, headers: Value) -> Value {
    json!({
        "id": "acc_m1",
        "account_id": "acc",
        "provider_message_id": "m1",
        "thread_id": "acc_t1",
        "provider_thread_id": "t1",
        "subject": "(No Subject)",
        "snippet": snippet,
        "from": { "name": "Jan", "email": "jan@example.com" },
        "to": [],
        "cc": [],
        "bcc": [],
        "reply_to": null,
        "body": { "text": "", "html": "" },
        "attachments": [],
        "headers": headers,
        "size_estimate": 100,
        "is_newsletter": false,
        "is_auto_reply": false,
        "created_at": "2026-12-28T06:00:00Z",
        "updated_at": "2026-12-28T06:00:00Z",
    })
}

replay! { "messages.json":
    parses_a_message "parseGmailMessage" => |replay| replay
        .differs("empty references", from_jan("", json!({ "message_id": "", "references": [] })))
        .differs("spaces around the references", from_jan("", json!({
            "message_id": "",
            "references": ["<1@example.com>", "<2@example.com>"],
        })))
        .differs(
            "entity above the last code point",
            from_jan("a \u{fffd} b", json!({ "message_id": "" })),
        )
        .run(|case| {
            let message = case.arg::<GmailMessage>("message");
            json!(parse_message(&case.text("accountId"), &message))
        });
}
