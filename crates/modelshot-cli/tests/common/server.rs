//! A server on this computer that answers as a test tells it to.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A request as it arrived.
#[derive(Clone, Debug)]
pub struct Request {
    /// The method and the path, such as `GET /v1/models`.
    pub line: String,
    pub body: String,
}

pub struct Server {
    pub address: String,
    seen: Arc<Mutex<Vec<Request>>>,
}

impl Server {
    /// Answer every request with a status and a JSON body. The server ends
    /// with the test.
    pub fn start(answer: impl Fn(usize, &Request) -> (u16, String) + Send + 'static) -> Self {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", socket.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let kept = seen.clone();
        std::thread::spawn(move || {
            for stream in socket.incoming().flatten() {
                let Some(request) = read(&stream) else {
                    continue;
                };
                let count = {
                    let mut all = kept.lock().unwrap();
                    all.push(request.clone());
                    all.len() - 1
                };
                let (status, body) = answer(count, &request);
                let mut stream = stream;
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        Self { address, seen }
    }

    /// A model behind the OpenAI-compatible interface that always says this.
    pub fn saying(text: &str) -> Self {
        let body = Self::reply(text);
        Self::start(move |_, _| (200, body.clone()))
    }

    /// The body of its answer.
    pub fn reply(text: &str) -> String {
        serde_json::json!({
            "model": "local-fixture",
            "choices": [{"message": {"content": text}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 2},
        })
        .to_string()
    }

    pub fn requests(&self) -> Vec<Request> {
        self.seen.lock().unwrap().clone()
    }
}

fn read(stream: &TcpStream) -> Option<Request> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first).ok()?;
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    let line = first
        .rsplit_once(' ')
        .map_or(first.trim(), |(line, _)| line);
    Some(Request {
        line: line.to_owned(),
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}
