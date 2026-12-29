//! A web server that misbehaves on demand.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

/// How the server answers one request.
#[derive(Clone, Copy, Debug)]
pub enum Answer {
    /// As Hugging Face does: the whole file or the range that was asked for.
    Good,
    /// The whole file, whatever was asked for.
    WholeFile,
    /// Closes the connection after so many bytes of the body.
    CutAfter(usize),
    /// The whole file, closed after so many bytes.
    WholeFileCutAfter(usize),
    /// Says nothing more after so many bytes of the body.
    SilentAfter(usize),
    /// Claims that the file has another length.
    Total(usize),
    Status(u16),
    /// Sends the client to the same address again.
    Redirect,
}

pub struct Server {
    pub url: &'static str,
    /// The `Range` header of every request, in order.
    pub ranges: Receiver<Option<String>>,
}

impl Server {
    /// Serves `content` with one answer per request. The last one repeats.
    pub fn start(content: &'static [u8], answers: &'static [Answer]) -> Server {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/model.gguf", listener.local_addr().unwrap());
        let (sender, ranges) = channel();
        thread::spawn(move || {
            for (index, stream) in listener.incoming().enumerate() {
                let answer = answers[index.min(answers.len() - 1)];
                let stream = stream.unwrap();
                let range = read_request(&stream);
                if sender.send(range.clone()).is_err() {
                    return;
                }
                thread::spawn(move || reply(stream, content, range.as_deref(), answer));
            }
        });
        Server {
            url: url.leak(),
            ranges,
        }
    }

    pub fn requests(&self) -> Vec<Option<String>> {
        self.ranges.try_iter().collect()
    }
}

fn read_request(stream: &TcpStream) -> Option<String> {
    let mut range = None;
    for line in BufReader::new(stream).lines() {
        let line = line.unwrap();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(": ")
            && name.eq_ignore_ascii_case("range")
        {
            range = Some(value.to_owned());
        }
    }
    range
}

fn reply(mut stream: TcpStream, content: &[u8], range: Option<&str>, answer: Answer) {
    let whole_file = matches!(answer, Answer::WholeFile | Answer::WholeFileCutAfter(_));
    let from = range
        .filter(|_| !whole_file)
        .map(|range| range["bytes=".len()..range.len() - 1].parse().unwrap());
    let total = match answer {
        Answer::Total(total) => total,
        _ => content.len(),
    };
    let start = from.unwrap_or(0);
    let head = match (answer, from) {
        (Answer::Status(status), _) => format!("{status} Sorry\r\nContent-Length: 0"),
        (Answer::Redirect, _) => "302 Found\r\nLocation: /again\r\nContent-Length: 0".to_owned(),
        (_, Some(from)) => format!(
            "206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{}/{total}",
            total - from,
            total - 1
        ),
        (_, None) => format!("200 OK\r\nContent-Length: {total}"),
    };
    let body = match answer {
        Answer::Status(_) | Answer::Redirect => &[],
        Answer::CutAfter(length)
        | Answer::WholeFileCutAfter(length)
        | Answer::SilentAfter(length) => &content[start..start + length],
        _ => &content[start..],
    };
    // The client may be gone already, which is what some tests want.
    let _ = write!(stream, "HTTP/1.1 {head}\r\nConnection: close\r\n\r\n");
    let _ = stream.write_all(body);
    if matches!(answer, Answer::SilentAfter(_)) {
        thread::sleep(Duration::from_secs(60));
    }
}
