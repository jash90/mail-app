//! The network half of a download. It has its own thread, because nothing can
//! interrupt a name lookup or a connect that hangs. The caller stops listening
//! instead, and the thread ends on its own when its timeouts run out.

use std::io::Read;
use std::sync::Once;
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::thread;
use std::time::Duration;

use ureq::http::{HeaderMap, StatusCode, header};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body};

use crate::LlmError;

const PIECE: usize = 64 * 1024;
/// Pieces that may wait for the disk before the network has to pause.
const WAITING_PIECES: usize = 16;

pub enum Event {
    /// The answer begins at byte `from` of a file with `total` bytes.
    Start {
        from: u64,
        total: Option<u64>,
    },
    Data(Vec<u8>),
    End,
    /// The server does not have the bytes that were asked for.
    BadRange,
    Failed(LlmError),
}

/// One request. Dropping it closes the connection.
pub struct Transfer {
    agent: Agent,
    events: Receiver<Event>,
}

impl Transfer {
    /// Asks for `url` from byte `from` on. `patience` is the longest silence it accepts.
    pub fn start(url: &str, from: u64, patience: Duration) -> Result<Transfer, LlmError> {
        let agent = agent(patience);
        let (sender, events) = sync_channel(WAITING_PIECES);
        let (url, worker) = (url.to_owned(), agent.clone());
        thread::Builder::new()
            .name("model-download".to_owned())
            .spawn(move || {
                // An error means that nobody listens any more.
                let _ = run(&worker, &url, from, &sender);
            })
            .map_err(LlmError::File)?;
        Ok(Transfer { agent, events })
    }

    /// The next event, or `None` when there is none after `wait`.
    pub fn next(&self, wait: Duration) -> Option<Event> {
        match self.events.recv_timeout(wait) {
            Ok(event) => Some(event),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                let reason = "the download thread is gone".to_owned();
                Some(Event::Failed(LlmError::Network(reason)))
            }
        }
    }
}

impl Drop for Transfer {
    fn drop(&mut self) {
        self.agent.clone().shutdown();
    }
}

/// ring, because it needs the least from the tools that build for other systems.
#[expect(
    deprecated,
    reason = "ring lacks post-quantum keys, which a public file does not need"
)]
fn install_crypto() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // Fails only when the program has chosen a provider already.
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

fn agent(patience: Duration) -> Agent {
    install_crypto();
    let tls = TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::WebPki)
        .build();
    Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        // A compressed answer would not fit the byte counts.
        .accept_encoding("identity")
        .timeout_resolve(Some(patience))
        .timeout_connect(Some(patience))
        .timeout_recv_response(Some(patience))
        .timeout_per_read(Some(patience))
        .build()
        .new_agent()
}

type Listener = SyncSender<Event>;
type Gone = std::sync::mpsc::SendError<Event>;

fn run(agent: &Agent, url: &str, from: u64, listener: &Listener) -> Result<(), Gone> {
    let mut request = agent.get(url);
    if from > 0 {
        request = request.header(header::RANGE, format!("bytes={from}-"));
    }
    let response = match request.call() {
        Ok(response) => response,
        Err(error) => return listener.send(Event::Failed(network(&error))),
    };
    let (head, body) = response.into_parts();
    match head.status {
        StatusCode::OK => listener.send(Event::Start {
            from: 0,
            total: body.content_length(),
        })?,
        StatusCode::PARTIAL_CONTENT => match content_range(&head.headers) {
            Some((from, total)) => listener.send(Event::Start { from, total })?,
            None => return listener.send(Event::BadRange),
        },
        StatusCode::RANGE_NOT_SATISFIABLE => return listener.send(Event::BadRange),
        status => return listener.send(Event::Failed(LlmError::Server(status.as_u16()))),
    }
    pass_on(body, listener)
}

fn pass_on(body: Body, listener: &Listener) -> Result<(), Gone> {
    let mut reader = body.into_reader();
    loop {
        let mut piece = vec![0; PIECE];
        match reader.read(&mut piece) {
            Ok(0) => return listener.send(Event::End),
            Ok(length) => {
                piece.truncate(length);
                listener.send(Event::Data(piece))?;
            }
            Err(error) => return listener.send(Event::Failed(network(&error))),
        }
    }
}

/// `bytes 100-199/200`: the first byte and the length of the whole file.
fn content_range(headers: &HeaderMap) -> Option<(u64, Option<u64>)> {
    let value = headers.get(header::CONTENT_RANGE)?.to_str().ok()?;
    let (range, total) = value.strip_prefix("bytes ")?.split_once('/')?;
    let (first, _) = range.split_once('-')?;
    Some((first.trim().parse().ok()?, total.trim().parse().ok()))
}

fn network(error: &dyn std::error::Error) -> LlmError {
    LlmError::Network(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(value: &'static str) -> Option<(u64, Option<u64>)> {
        let mut headers = HeaderMap::new();
        headers.insert(header::CONTENT_RANGE, value.parse().unwrap());
        content_range(&headers)
    }

    #[test]
    fn a_content_range_tells_start_and_total() {
        assert_eq!(range("bytes 100-199/200"), Some((100, Some(200))));
        assert_eq!(range("bytes 0-9/*"), Some((0, None)));
        assert_eq!(range("bytes */200"), None);
        assert_eq!(range("lines 1-2/3"), None);
        assert_eq!(content_range(&HeaderMap::new()), None);
    }
}
