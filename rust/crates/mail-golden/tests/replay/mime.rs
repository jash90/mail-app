use mail_kernel::encoding::base64_url_encode;
use mail_kernel::gmail::{Header, Payload};
use mail_kernel::mime::{create_raw_email, extract_attachments, extract_body, header};
use mail_kernel::types::ComposeMail;
use serde_json::{Value, json};

fn file(name: &str, content_id: Option<&str>, is_inline: bool) -> Value {
    let mut file = json!({
        "id": format!("att-{name}"), "message_id": "m1", "filename": name,
        "mime_type": "image/png", "size": 2048, "is_inline": is_inline,
    });
    if let Some(id) = content_id {
        file["content_id"] = json!(id);
    }
    file
}

/// A mail as it is sent. `rest` holds the lines below its first headers.
fn mail(to: &str, subject: &str, rest: &[&str]) -> String {
    let mut lines = vec![format!("To: {to}"), format!("Subject: {subject}")];
    lines.push("MIME-Version: 1.0".into());
    lines.extend(rest.iter().map(|line| line.to_string()));
    base64_url_encode(&lines.join("\r\n"))
}

const HTML: &str = "Content-Type: text/html; charset=UTF-8";
const BASE64: &str = "Content-Transfer-Encoding: base64";

replay! { "mime.json":
    finds_a_header "getHeader" => |replay| replay.run(|case| {
        json!(header(&case.arg::<Vec<Header>>("headers"), &case.text("name")))
    });

    extracts_the_body "extractBody" =>
        |replay| replay.run(|case| json!(extract_body(&case.arg::<Payload>("payload"))));

    extracts_the_attachments "extractAttachments" => |replay| replay
        .differs(
            "header names in other letters",
            vec![file("logo.png", Some("<logo@example.com>"), true)],
        )
        .differs("inline in capitals", vec![file("logo.png", None, true)])
        .differs("inline in the file name", vec![file("inline-skates.png", None, false)])
        .differs("message that is only a file", vec![file("skan.png", None, false)])
        .run(|case| json!(extract_attachments(&case.text("messageId"), &case.arg("payload"))));

    writes_a_mail "createRawEmail" => |replay| replay
        .differs(
            "text that looks like HTML",
            // if a&lt;b &amp; c&gt;d<br>then &lt;stop&gt;
            mail("ola@example.com", "Test", &[
                HTML, BASE64, "", "aWYgYSZsdDtiICZhbXA7IGMmZ3Q7ZDxicj50aGVuICZsdDtzdG9wJmd0Ow==",
            ]),
        )
        .differs(
            "quotes in a name",
            mail("\"Jan \\\"Janek\\\" Kowalski\" <jan@example.com>", "Test", &[
                HTML, BASE64, "", "SGVq",
            ]),
        )
        .differs(
            "backslash in a name",
            mail("\"BIURO\\\\jan\" <jan@example.com>", "Test", &[HTML, BASE64, "", "SGVq"]),
        )
        .differs(
            "line break in the subject",
            mail("ola@example.com", "Test Bcc: other@example.com", &[HTML, BASE64, "", "SGVq"]),
        )
        .differs(
            "with a file",
            mail("ola@example.com", "Skan", &[
                "Content-Type: multipart/mixed; boundary=\"----=_Part_1798444800000\"",
                "",
                "------=_Part_1798444800000",
                HTML,
                BASE64,
                "",
                "VyB6YcWCxIVjem5pa3U=",
                "------=_Part_1798444800000",
                "Content-Type: text/plain; name=\"skan.txt\"",
                "Content-Disposition: attachment; filename=\"skan.txt\"",
                BASE64,
                "",
                "WmHFvMOzxYLEhw==",
                "------=_Part_1798444800000--",
            ]),
        )
        .run(|case| {
            let mail = case.arg::<ComposeMail>("data");
            json!(create_raw_email(&mail, case.now().as_millisecond()))
        });
}
