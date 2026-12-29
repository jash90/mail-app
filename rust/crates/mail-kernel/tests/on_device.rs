//! The request for a summary as a model on the device gets it.

use mail_kernel::chat::Role;
use mail_kernel::on_device::on_device_messages;

/// The language that the model is told to write.
fn language(subject: &str, snippet: &str) -> &'static str {
    let messages = on_device_messages(subject, snippet);
    let system = &messages[0].content;
    let asks_for = |language: &str| system.contains(&format!("short sentences in {language}."));
    match (asks_for("Polish"), asks_for("English")) {
        (true, false) => "Polish",
        (false, true) => "English",
        _ => panic!("no clear language: {system}"),
    }
}

#[test]
fn polish_mail_gets_a_polish_summary() {
    for (subject, snippet) in [
        ("Kino w sobotę?", "Świetnie, do zobaczenia!"),
        ("Re: Obiad?", "Dziś nie dam rady, może w piątek?"),
        (
            "Twój lot jest opóźniony",
            "Lot PR 482 z Krakowa do Rzymu wystartuje o 14:20 zamiast o 12:05.",
        ),
        (
            "Code review: moduł płatności",
            "Dzięki za uwagi! Dodałem test na timeout. Piotr",
        ),
        // Many people write without the Polish letters
        (
            "Spotkanie",
            "Dzien dobry, spotkanie jest przeniesione na srode, prosze o potwierdzenie",
        ),
    ] {
        assert_eq!(language(subject, snippet), "Polish", "{subject}");
    }
}

#[test]
fn any_other_mail_gets_an_english_summary() {
    for (subject, snippet) in [
        (
            "Your order has shipped",
            "Hi Anna, your order #4471 left our warehouse today.",
        ),
        ("Tomorrow", "Hi Łukasz, see you at the office."),
        (
            "Contract review",
            "Can we move the call with Świątek to Tuesday? Please send the draft to Łukasz.",
        ),
        (
            "Rechnung",
            "Sehr geehrter Herr Kowalski, anbei erhalten Sie die Rechnung für Januar.",
        ),
        (
            "Pagamento",
            "Olá, o pagamento do boleto foi feito na segunda, obrigado por avisar.",
        ),
        (
            "Reunión",
            "La reunión será el jueves a las once en la oficina.",
        ),
        ("", "1234"),
        ("", ""),
    ] {
        assert_eq!(language(subject, snippet), "English", "{subject}");
    }
}

#[test]
fn the_example_is_in_the_language_of_the_summary() {
    let system = |subject, snippet| on_device_messages(subject, snippet)[0].content.clone();
    let polish = system("Kino w sobotę?", "Świetnie, do zobaczenia!");
    assert!(polish.contains("Przegląd pieca") && !polish.contains("Boiler check"));
    let english = system("Your order", "It is on the way to you.");
    assert!(english.contains("Boiler check") && !english.contains("Przegląd pieca"));
}

#[test]
fn the_mail_stands_in_a_message_of_its_own() {
    let messages = on_device_messages("Kino w sobotę?", "Świetnie, do zobaczenia!");
    let roles: Vec<_> = messages.iter().map(|it| it.role).collect();
    assert_eq!(roles, [Role::System, Role::User]);
    assert_eq!(
        messages[1].content,
        "Subject: Kino w sobotę?\nContent: Świetnie, do zobaczenia!"
    );
    assert!(!messages[0].content.contains("Kino"));
    // As in the current app, a line without a text is left out
    assert_eq!(on_device_messages("Kino", "")[1].content, "Subject: Kino");
}
