use mail_kernel::batch::parse_multipart_response;
use serde_json::{Value, json};

/// How many objects and lists lie within each other.
fn depth(value: &Value) -> usize {
    let inside: Vec<&Value> = match value {
        Value::Object(fields) => fields.values().collect(),
        Value::Array(items) => items.iter().collect(),
        _ => return 0,
    };
    1 + inside.into_iter().map(depth).max().unwrap_or(0)
}

/// A body that is nested deeper than this is recorded as its depth.
const MAX_DEPTH: usize = 100;

fn recorded(body: Option<&Value>) -> Value {
    match body.map(depth) {
        Some(depth) if depth > MAX_DEPTH => json!({ "depth": depth }),
        _ => json!(body),
    }
}

replay! { "batch.json":
    splits_the_answer_to_a_batch "parseMultipartResponseWithStatus" => |replay| replay
        .differs("half of an emoji", json!([{
            "status": 200,
            "body": { "snippet": "Zdjęcia \u{fffd}", "id": "\u{fffd}📸" },
            "contentId": "a",
        }]))
        .differs(
            "more parts within parts",
            json!([{ "status": 200, "body": null, "contentId": "a" }]),
        )
        .run(|case| {
            parse_multipart_response(&case.text("responseText"), &case.text("boundary"))
                .iter()
                .map(|part| json!({
                    "status": part.status,
                    "body": recorded(part.body.as_ref()),
                    "contentId": part.content_id,
                }))
                .collect::<Value>()
        });
}
