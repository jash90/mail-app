use mail_kernel::gmail::GmailThread;
use mail_kernel::transform::map_thread;
use serde_json::{Value, json};

replay! { "transform.json":
    maps_a_thread "mapGmailThreadToEmailThread" => |replay| replay
        .differs("without a date", Value::Null)
        .differs("entity above the last code point", json!({
            "id": "acc_t1",
            "account_id": "acc",
            "provider_thread_id": "t1",
            "subject": "Hej",
            "snippet": "\u{fffd}",
            "participants": [{ "name": "Jan", "email": "jan@example.com" }],
            "last_message_at": "2026-12-28T06:00:00Z",
            "message_count": 1,
            "is_read": true,
            "is_starred": false,
            "is_archived": false,
            "is_trashed": false,
            "is_newsletter": false,
            "is_auto_reply": false,
            "label_ids": ["INBOX"],
            "created_at": "2026-12-28T06:00:00Z",
            "updated_at": "2026-12-28T08:00:00Z",
        }))
        .run(|case| {
            let thread = case.arg::<GmailThread>("thread");
            json!(map_thread(&case.text("accountId"), &thread, case.now()))
        });
}
