use mail_kernel::dates::{format_duration, relative_date_coarse, relative_date_fine};
use serde_json::json;

replay! { "formatDate.json":
    writes_a_coarse_date "formatRelativeDateCoarse" => |replay| replay
        .differs("a moment ahead of the clock", "Today")
        .differs("three days ahead of the clock", "Today")
        .run(|case| json!(relative_date_coarse(case.arg("iso"), &case.clock())));

    writes_a_fine_date "formatRelativeDateFine" =>
        |replay| replay.run(|case| json!(relative_date_fine(case.arg("dateString"), &case.clock())));

    writes_a_duration "formatDuration" =>
        |replay| replay.run(|case| json!(format_duration(case.arg("ms"))));
}
