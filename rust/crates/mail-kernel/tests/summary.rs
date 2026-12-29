//! What is kept of the answer of a model.

use mail_kernel::summary::{SUMMARY_LIMIT, clean_summary};

fn cleaned(raw: &str) -> String {
    clean_summary(raw).expect("a summary")
}

/// Text of this many characters without a sentence end.
fn words(length: usize) -> String {
    "słowo ".chars().cycle().take(length).collect()
}

/// A sentence that is long enough to be a summary of its own.
fn long_sentence() -> String {
    format!("{} koniec.", words(SUMMARY_LIMIT / 2))
}

#[test]
fn a_short_answer_is_only_trimmed() {
    assert_eq!(
        cleaned("\n Faktura na 123,00 zł \n"),
        "Faktura na 123,00 zł"
    );
    assert_eq!(cleaned("Jedno. Drugie"), "Jedno. Drugie");
}

#[test]
fn thoughts_are_dropped() {
    for raw in [
        "<think>Hm.</think>Wynik.",
        "<think>\n\n</think>\n\nWynik.",
        "Hm, the prompt opened the block.</think> Wynik.",
        "<think>a</think>Wynik.<think>b</think>",
        "<think>a <think>b</think></think>Wynik.",
        "Wynik. <think>The tokens ran out",
    ] {
        assert_eq!(cleaned(raw), "Wynik.", "{raw}");
    }
}

#[test]
fn an_empty_answer_is_no_summary() {
    for raw in [
        "",
        " \n",
        "<think>Hm.</think>\n",
        "<think>The tokens ran out",
    ] {
        assert_eq!(clean_summary(raw), None, "{raw}");
    }
}

#[test]
fn the_limit_counts_characters() {
    let fits = "ż".repeat(SUMMARY_LIMIT);
    assert_eq!(cleaned(&fits), fits);
    let too_long = "ż".repeat(SUMMARY_LIMIT + 1);
    let expected = format!("{}…", "ż".repeat(SUMMARY_LIMIT - 1));
    assert_eq!(cleaned(&too_long), expected);
}

#[test]
fn a_long_answer_ends_with_its_last_whole_sentence() {
    for end in [
        "Koniec.",
        "Koniec!",
        "Koniec?",
        "Koniec…",
        "Koniec?!",
        "„Koniec.”",
        "(Koniec.)",
    ] {
        let start = format!("{}Pierwsze. {end}", words(300));
        let raw = format!("{start} Dalej {}", words(300));
        assert_eq!(cleaned(&raw), start);
    }
}

#[test]
fn a_sentence_may_fill_the_limit() {
    let sentence = format!("{}.", "a".repeat(SUMMARY_LIMIT - 1));
    assert_eq!(cleaned(&format!("{sentence} Dalej.")), sentence);
    // One character more, and it does not fit
    let sentence = format!("{}.", "a".repeat(SUMMARY_LIMIT));
    assert!(cleaned(&format!("{sentence} Dalej.")).ends_with("a…"));
    let first = long_sentence();
    let room = SUMMARY_LIMIT - first.chars().count();
    // The quotation mark after the point is one too many
    let quoted = format!("{first} „{}.” Dalej.", "a".repeat(room - 3));
    assert_eq!(cleaned(&quoted), first);
    // The point at the limit is part of a number
    let number = format!("{first} {}.5", "1".repeat(room - 2));
    assert_eq!(cleaned(&number), first);
}

/// Bielik 1.5B on a newsletter of the demo mailbox.
const LIST: &str = "Cel: Optymalizacja wydajności aplikacji mobilnej oraz dostępność dla osób z niepełnosprawnościami.\n\n\
    **Szybszy start aplikacji:**\n\
    - Optymalizacja ładowania danych (np. CLS, lazy loading)\n\
    - Kompresja obrazów i plików (np. WebP)\n\
    - Wykorzystanie API Google Performance Insights\n\n\
    **Dobre praktyki dostępności:**\n\
    - Dodawanie alternatywnych tekstów do obrazów (alt tags)\n\
    - Zapewnienie odpowiednich etykiet dla wszystkich elementów interfejsu\n\
    - Testowanie aplikacji z użyciem narzędzi do sprawdzania dostępności\n\n\
    **Wywiad:**\n\
    Zespół tworzący otwartą bibliotekę, skupiający się na dostępności i skalowalności.";

#[test]
fn an_early_sentence_end_does_not_cost_the_rest() {
    let greeting = format!("Hej! {}", "- punkt bez kropki\n".repeat(40));
    let link = format!("Hej! Link: https://example.com/{}", "a".repeat(600));
    for raw in [LIST, &greeting, &link] {
        let summary = cleaned(raw);
        assert!(raw.starts_with(summary.trim_end_matches('…')), "{summary}");
        let length = summary.chars().count();
        assert!(length > SUMMARY_LIMIT - 30, "{length}: {summary}");
        assert!(length <= SUMMARY_LIMIT, "{length}: {summary}");
    }
    // Half of the limit is enough for a whole sentence
    let raw = format!("{} Dalej {}", long_sentence(), words(400));
    assert_eq!(cleaned(&raw), long_sentence());
}

#[test]
fn a_point_inside_a_sentence_does_not_end_it() {
    for inside in [
        "przy ul. Testowej 5",
        "o godz. 14:00",
        "opłata 50 zł. miesięcznie",
        "tel. 123 456 789",
        "np. Kowalski",
        "na www.example.com jest",
        "wersja 2.4 i",
        "dnia 31.12.2026 i",
        "punkt 1. Zakup",
        "punkt 12. Zakup",
        "J. Kowalski",
        "e.g. Monday",
        "z limitem maks. 30 dni",
        "rabat min. 10 zł",
        "zgodnie z art. 15 RODO",
        "ust. 2 regulaminu",
        "pkt. 3 umowy",
        "poz. 7 na fakturze",
        "str. 12 raportu",
        "ul. Testowa 5 lok. 7",
        "w dn. 5 stycznia",
        "tj. Kowalski",
        "książka pt. „Czysty kod”",
        "dla klientów m.in. Banku Przykładowego",
        "dr hab. Jan Kowalski",
        "lek. Anna Nowak",
        "ks. Jan Kowalski",
        "tel. 22 123 45 67 wew. 8",
        "w pok. 12",
        "Invoice No. 7",
        "the St. Mary school",
        "czekamy… i dalej",
    ] {
        let first = long_sentence();
        let raw = format!("{first} Drugie {}{inside} {}", words(150), words(200));
        assert_eq!(cleaned(&raw), first, "{inside}");
    }
}

#[test]
fn without_a_sentence_end_it_stops_after_a_word() {
    let summary = cleaned(&words(SUMMARY_LIMIT + 100));
    assert!(summary.ends_with("słowo…"), "{summary}");
    assert!(summary.chars().count() <= SUMMARY_LIMIT);
    assert!(summary.chars().count() > SUMMARY_LIMIT - 10);

    // The word that ends right at the limit is whole
    let raw = format!(
        "{} {} dalej",
        "a".repeat(400),
        "b".repeat(SUMMARY_LIMIT - 402)
    );
    assert!(cleaned(&raw).ends_with("b…"));
    assert_eq!(cleaned(&raw).chars().count(), SUMMARY_LIMIT);
    let raw = format!("{}, {}", "a".repeat(400), "b".repeat(400));
    assert_eq!(cleaned(&raw), format!("{}…", "a".repeat(400)));
}

#[test]
fn no_length_breaks_the_limit() {
    let text = "Zażółć gęślą jaźń 📸 np. dziś. Kwota 12,50 zł! Czy „tak”? ".repeat(20);
    for length in 0..text.chars().count() {
        let raw: String = text.chars().take(length).collect();
        let Some(summary) = clean_summary(&raw) else {
            assert!(raw.trim().is_empty());
            continue;
        };
        assert!(summary.chars().count() <= SUMMARY_LIMIT, "{length}");
        assert!(raw.starts_with(summary.trim_end_matches('…')), "{length}");
        let is_cut = raw.trim().chars().count() > SUMMARY_LIMIT;
        assert!(!is_cut || summary.chars().count() >= SUMMARY_LIMIT / 2);
    }
}
