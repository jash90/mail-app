//! Answers that JavaScript reads and serde_json alone would refuse.

use mail_kernel::gmail::{GmailThread, Header};
use mail_kernel::json::from_json;
use serde_json::{Value, json};

fn read(text: &str) -> Value {
    from_json(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

#[test]
fn half_of_a_character_becomes_a_replacement_character() {
    for (text, value) in [
        (r#""Zdj\u0119cia \ud83d""#, "Zdjęcia \u{fffd}"),
        (r#""\uD83D\u0119""#, "\u{fffd}ę"),
        (r#""\udcf8 📸""#, "\u{fffd} 📸"),
        (r#""\u0119\udcf8""#, "ę\u{fffd}"),
        (r#""\udcf8\udcf8""#, "\u{fffd}\u{fffd}"),
        (r#""\udcf8\ud83d""#, "\u{fffd}\u{fffd}"),
        (r#""\ud83d\ud83d\udcf8""#, "\u{fffd}📸"),
        (r#""\ud83d\n""#, "\u{fffd}\n"),
        (r#""\\\ud83d""#, "\\\u{fffd}"),
    ] {
        assert_eq!(read(text), json!(value), "{text}");
    }
}

#[test]
fn everything_else_stays_as_it_is() {
    for (text, value) in [
        (r#""\ud83d\udcf8 \uD83D\uDCF8""#, "📸 📸"),
        // An escaped backslash and plain letters after it
        (r#""C:\\ud83d""#, r"C:\ud83d"),
        (r#""\ud7ff\ue000""#, "\u{d7ff}\u{e000}"),
        (r#""ud83d \" \/ ż""#, "ud83d \" / ż"),
    ] {
        assert_eq!(read(text), json!(value), "{text}");
    }
}

#[test]
fn broken_json_stays_broken() {
    for text in [
        "",
        "{",
        r#""\ud83"#,
        r#""\ud83d"#,
        r#""\ę""#,
        r#""\"#,
        r#""\ud8zz""#,
    ] {
        assert!(from_json::<Value>(text).is_err(), "{text}");
    }
}

#[test]
fn a_thread_survives_what_the_api_leaves_out() {
    let thread: GmailThread = from_json(
        r#"{"id": "t1", "snippet": "\ud83d", "messages": [{"payload": {"headers": [{"name": "Subject"}]}}]}"#,
    )
    .expect("a thread");
    let subject = Header {
        name: "Subject".into(),
        value: String::new(),
    };
    assert_eq!(thread.messages[0].payload.headers, [subject]);
    assert_eq!(thread.snippet.as_deref(), Some("\u{fffd}"));
}
