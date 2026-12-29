use mail_kernel::mail_day::{day_key, format_mail_day, format_mail_time};
use serde_json::json;

replay! { "mailDay.json":
    keys_a_day "getDayKey" =>
        |replay| replay.run(|case| json!(day_key(case.arg("date"), &case.zone())));

    writes_the_time "formatMailTime" =>
        |replay| replay.run(|case| json!(format_mail_time(case.arg("date"), &case.zone())));

    writes_the_heading_of_a_day "formatMailDay" =>
        |replay| replay.run(|case| json!(format_mail_day(case.arg("date"), &case.clock())));
}
