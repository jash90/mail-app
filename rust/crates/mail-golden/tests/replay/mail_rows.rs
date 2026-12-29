use crate::rows_to_json;
use mail_kernel::mail_rows::{RowOptions, build_mail_rows};
use mail_kernel::types::Thread;

replay! { "mailRows.json":
    builds_the_rows "buildMailRows" => |replay| replay.run(|case| {
        let threads = case.arg::<Vec<Thread>>("threads");
        let options = RowOptions {
            user_email: &case.text("userEmail"),
            open_keys: &case.arg("openKeys"),
            ask_ids: &case.arg("askIds"),
            clock: &case.clock(),
        };
        rows_to_json(&build_mail_rows(&threads, &options), &threads)
    });
}
