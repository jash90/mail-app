use mail_kernel::gmail::Header;
use mail_kernel::text::{clean_header_text, clean_snippet};
use serde_json::json;

replay! { "text.json":
    cleans_a_header "cleanHeaderText" => |replay| replay.run(|case| {
        let headers = case.arg::<Vec<Header>>("headers");
        let fallback = case.arg::<Option<String>>("fallback").unwrap_or_default();
        json!(clean_header_text(&headers, &case.text("name"), &fallback))
    });

    cleans_a_snippet "cleanSnippet" => |replay| replay
        .differs("above the last code point", "a \u{fffd} b")
        .run(|case| json!(clean_snippet(&case.text("snippet"))));
}
