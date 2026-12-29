//! What goes into the app and what comes out of it.

use mail_kernel::chat::ChatMessage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tab {
    #[default]
    Inbox,
    Summary,
}

/// What the user wants. One that makes no sense at the moment does nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Intent {
    SelectTab(Tab),
    /// The key of the row.
    ToggleBundle(String),
    /// The id of the thread.
    OpenThread(String),
    CloseThread,
    /// A link in a mail, as the web view hands it over.
    OpenLink(String),
    RestartSummaries,
    /// The id of the thread.
    RetrySummary(String),
    DownloadModel,
    CancelDownload,
    DeleteModel,
}

/// What the runtime reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// What is on the disk now. Also comes without a question, before the error
    /// of a job that has found no model.
    ModelChecked {
        installed: bool,
    },
    /// In bytes, with what an earlier attempt has left.
    DownloadProgress {
        done: u64,
        total: u64,
    },
    /// The error is a text for the user.
    DownloadFinished(Result<(), String>),
    DownloadCancelled,
    /// The raw answer (see [`crate::models::checked_answer`]) or a text for
    /// the user. A job that was stopped may still answer or not: nobody listens.
    SummaryFinished {
        job: u64,
        result: Result<String, String>,
    },
}

/// What the runtime has to do, in the order given. It has to hold one model in
/// memory and give it one job at a time: a stopped job ends before the next one
/// begins, and a model is released before its file is deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Answered with [`Event::ModelChecked`].
    CheckModel,
    /// Ends with [`Event::DownloadFinished`] or [`Event::DownloadCancelled`].
    DownloadModel,
    CancelDownload,
    /// Answered with [`Event::ModelChecked`], because it can fail.
    DeleteModel,
    /// Loads the model if it is not in memory and answers with
    /// [`Event::SummaryFinished`].
    Summarize {
        job: u64,
        messages: Vec<ChatMessage>,
    },
    StopSummary {
        job: u64,
    },
    /// Frees the memory of the model.
    ReleaseModel,
    /// A link that may leave the app.
    OpenUrl(String),
}
