//! What can go wrong. The texts are for the user: the model section of the app speaks Polish.
//! What a developer needs stands in the fields and in the log.

use std::io;

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    /// The caller asked to stop. Not a failure, so there is nothing to show.
    #[error("Anulowano")]
    Cancelled,

    #[error("Procesor tego urządzenia nie obsługuje instrukcji, których potrzebuje model ({0}).")]
    UnsupportedCpu(&'static str),
    #[error("Nie udało się wczytać modelu: {0}")]
    Load(String),
    #[error("Tekst jest za długi dla modelu.")]
    PromptTooLong { tokens: usize, context: usize },
    #[error("Model przerwał pracę: {0}")]
    Generate(String),
    #[error("Model zwrócił pustą odpowiedź")]
    EmptyAnswer,

    #[error("Brak połączenia z serwerem. Sprawdź sieć i spróbuj ponownie.")]
    Network(String),
    #[error("Serwer nie wydał pliku modelu (HTTP {0}). Spróbuj ponownie później.")]
    Server(u16),
    #[error("Za mało miejsca. Model potrzebuje {} MB wolnego miejsca.", megabytes(*.needed))]
    NoSpace { needed: u64 },
    #[error(
        "Plik modelu jest nieprawidłowy ({} MB zamiast ~{} MB). Spróbuj ponownie.",
        megabytes(*.actual),
        megabytes(*.expected)
    )]
    WrongSize { actual: u64, expected: u64 },
    #[error("Pobrany plik modelu jest uszkodzony. Spróbuj ponownie.")]
    WrongHash,
    #[error("Ten model jest już pobierany.")]
    Busy,
    #[error("Błąd pliku modelu: {0}")]
    File(#[source] io::Error),
}

fn megabytes(bytes: u64) -> u64 {
    bytes.div_ceil(1 << 20)
}
