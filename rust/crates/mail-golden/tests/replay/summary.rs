use mail_kernel::chat::Role;
use mail_kernel::summary::summary_messages;
use serde_json::{Value, json};

replay! { "summary.json":
    asks_for_a_summary "summarizeEmail" => |replay| replay.run(|case| {
        summary_messages(&case.text("subject"), &case.text("snippet"))
            .iter()
            .map(|message| {
                let role = match message.role {
                    Role::System => "system",
                    Role::User => "user",
                    Role::Assistant => "assistant",
                };
                json!({ "role": role, "content": message.content })
            })
            .collect::<Value>()
    });
}
