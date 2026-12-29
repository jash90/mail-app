use mail_kernel::participants::{sender, sender_name};
use mail_kernel::types::Thread;
use serde_json::json;

replay! { "sender.json":
    finds_the_sender "getSender" => |replay| replay.run(|case| {
        json!(sender(&case.arg::<Thread>("thread"), &case.text("userEmail")))
    });

    names_the_sender "getSenderName" => |replay| replay.run(|case| {
        json!(sender_name(&case.arg::<Thread>("thread"), &case.text("userEmail")))
    });
}
