use mail_kernel::address::{extract_participants, parse_email_address, parse_email_address_list};
use mail_kernel::gmail::GmailMessage;
use serde_json::{Value, json};

fn person(name: &str, email: &str) -> Value {
    json!({ "name": name, "email": email })
}

fn nameless(email: &str) -> Value {
    json!({ "name": null, "email": email })
}

replay! { "address.json":
    parses_an_address "parseEmailAddress" => |replay| replay
        .differs("no space before the bracket", person("Jan", "jan@example.com"))
        .differs("no space after the quotes", person("Jan Kowalski", "jan@example.com"))
        .differs("two spaces after the quotes", person("Jan Kowalski", "jan@example.com"))
        .differs("next line character before the address", person("Jan\u{85}", "jan@example.com"))
        .differs(
            "escaped quotes in the name",
            person("\"Dom i Ogród\" Sp. z o.o.", "biuro@example.com"),
        )
        .differs(
            "nickname in escaped quotes",
            person("Jan \"Janek\" Kowalski", "jan@example.com"),
        )
        .differs("nickname in quotes", person("Jan \"Janek\" Kowalski", "jan@example.com"))
        .differs("half of the name in quotes", person("\"Jan\" Kowalski", "jan@example.com"))
        .differs(
            "both ends of the name in quotes",
            person("\"Dom\" i \"Ogród\"", "biuro@example.com"),
        )
        .differs("escaped backslash in the name", person("BIURO\\jan", "jan@example.com"))
        .differs("space after the address", person("Jan Kowalski", "jan@example.com"))
        .differs("empty brackets", nameless(""))
        .differs("name as a comment", person("Cron Daemon", "root@example.com"))
        .run(|case| json!(parse_email_address(&case.text("addressString"))));

    parses_a_list_of_addresses "parseEmailAddressList" => |replay| replay
        .differs("comma in a quoted name", vec![
            person("Kowalski, Jan", "jan@example.com"),
            person("Nowak, Anna", "anna@example.com"),
        ])
        .differs("comma after an escaped quotation mark", vec![
            person("\"Dom\", Ogród", "biuro@example.com"),
            nameless("ola@example.com"),
        ])
        .differs("comma at the end", vec![nameless("a@example.com")])
        .differs("only a space", json!([]))
        .run(|case| json!(parse_email_address_list(&case.text("addressString"))));

    collects_the_participants "extractParticipants" => |replay| replay.run(|case| {
        json!(extract_participants(&case.arg::<Vec<GmailMessage>>("messages")))
    });
}
