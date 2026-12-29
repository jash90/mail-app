use mail_kernel::participants::{correspondent, sender_display_name};
use mail_kernel::types::Participant;
use serde_json::json;

replay! { "participantUtils.json":
    finds_the_correspondent "getCorrespondent" => |replay| replay.run(|case| {
        let participants = case.arg::<Vec<Participant>>("participants");
        json!(correspondent(&participants, &case.text("userEmail")))
    });

    names_the_first_sender "getSenderDisplayName" => |replay| replay.run(|case| {
        json!(sender_display_name(&case.arg::<Vec<Participant>>("participants")))
    });
}
