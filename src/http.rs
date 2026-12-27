//! Send one request to an app on this computer. Just enough HTTP/1.1 for
//! that, without TLS.

use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

/// A larger answer is not worth checking.
const MAX_ANSWER: usize = 32 * 1024 * 1024;

pub struct Request<'a> {
    pub method: &'a str,
    /// The path with its query.
    pub path: &'a str,
    pub headers: &'a [(String, String)],
    pub body: Option<&'a str>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub time: Duration,
}

impl Answer {
    pub fn header(&self, name: &str) -> Option<&str> {
        let found = self
            .headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name));
        found.map(|(_, value)| value.as_str())
    }
}

/// An address on this computer, such as `http://localhost:3000/shop`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    host: String,
    pub port: u16,
    /// What comes after the port, without a slash at the end.
    pub path: String,
}

impl Local {
    pub fn new(port: u16) -> Self {
        Self {
            host: "localhost".to_owned(),
            port,
            path: String::new(),
        }
    }

    /// Requests can change data, so other computers are refused.
    pub fn parse(url: &str) -> Result<Self, String> {
        let refused =
            || format!("{url} is not an address on this computer, such as http://localhost:3000");
        let rest = url.strip_prefix("http://").ok_or_else(refused)?;
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (place, path) = rest.split_at(end);
        let (host, port) = match place.rfind(':') {
            // The colons inside `[::1]` are no port.
            Some(at) if !place.ends_with(']') => (&place[..at], &place[at + 1..]),
            _ => (place, "80"),
        };
        let port = port.parse().map_err(|_| refused())?;
        let host = match host {
            // Servers print these for "every address of this computer".
            "0.0.0.0" | "[::]" => "localhost",
            host => host,
        };
        if addresses(host).is_empty() || port == 0 {
            return Err(refused());
        }
        Ok(Self {
            host: host.to_owned(),
            port,
            path: path
                .split(['?', '#'])
                .next()
                .unwrap_or_default()
                .trim_end_matches('/')
                .to_owned(),
        })
    }

    /// Whether something accepts connections here.
    pub fn is_open(&self) -> bool {
        self.connect(Duration::from_millis(200)).is_ok()
    }

    fn connect(&self, timeout: Duration) -> io::Result<TcpStream> {
        let mut result = Err(io::ErrorKind::ConnectionRefused.into());
        // A server can listen on only one of the two addresses of localhost.
        for ip in addresses(&self.host) {
            result = TcpStream::connect_timeout(&SocketAddr::new(ip, self.port), timeout);
            if result.is_ok() {
                break;
            }
        }
        result
    }

    /// `Err` says why there is no whole answer.
    pub fn send(&self, request: &Request, timeout: Duration) -> Result<Answer, String> {
        let started = Instant::now();
        let mut stream = self
            .connect(timeout.min(Duration::from_secs(3)))
            .map_err(|_| "nothing accepts connections".to_owned())?;
        let given = |name: &str| {
            let mut names = request.headers.iter().map(|(n, _)| n);
            names.any(|n| n.eq_ignore_ascii_case(name))
        };
        let mut text = format!(
            "{} {}{} HTTP/1.1\r\n",
            request.method, self.path, request.path
        );
        for (name, value) in [
            ("Host", format!("{}:{}", self.host, self.port)),
            ("Accept", "*/*".to_owned()),
            ("User-Agent", "repro".to_owned()),
        ] {
            if !given(name) {
                text += &format!("{name}: {value}\r\n");
            }
        }
        for (name, value) in request.headers {
            text += &format!("{name}: {value}\r\n");
        }
        if request.body.is_some() || matches!(request.method, "POST" | "PUT" | "PATCH") {
            let length = request.body.map_or(0, str::len);
            text += &format!("Content-Length: {length}\r\n");
        }
        text += "Connection: close\r\n\r\n";
        text += request.body.unwrap_or_default();
        // A server may answer and close before it has read everything.
        let sent = stream.write_all(text.as_bytes());

        let mut reader = Reader::default();
        let mut buffer = vec![0; 64 * 1024];
        loop {
            let left = timeout.saturating_sub(started.elapsed());
            let late = || format!("no whole answer in {} s", timeout.as_secs());
            if left.is_zero() {
                return Err(late());
            }
            let _ = stream.set_read_timeout(Some(left));
            let count = match stream.read(&mut buffer) {
                Ok(count) => count,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err)
                    if matches!(
                        err.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    return Err(late());
                }
                Err(_) => 0,
            };
            reader.bytes.extend(&buffer[..count]);
            if reader.bytes.len() > MAX_ANSWER {
                return Err("the answer is larger than 32 MiB".to_owned());
            }
            if let Some((status, headers, body)) = reader.read(request.method, count == 0)? {
                return Ok(Answer {
                    status,
                    headers,
                    body,
                    time: started.elapsed(),
                });
            }
            if count == 0 {
                return Err(match (&sent, reader.bytes.is_empty()) {
                    (Ok(()), false) => "the connection closed in the middle of the answer",
                    _ => "the connection closed without an answer",
                }
                .to_owned());
            }
        }
    }
}

/// The addresses of a name of this computer, or none for another name.
fn addresses(host: &str) -> Vec<IpAddr> {
    let host = host.to_ascii_lowercase();
    if host == "localhost" || host.ends_with(".localhost") {
        return vec![Ipv4Addr::LOCALHOST.into(), Ipv6Addr::LOCALHOST.into()];
    }
    let host = host.trim_start_matches('[').trim_end_matches(']');
    match host.parse::<IpAddr>() {
        Ok(ip) if ip.is_loopback() => vec![ip],
        _ => Vec::new(),
    }
}

type Head = (u16, Vec<(String, String)>);
type Parts = (u16, Vec<(String, String)>, Vec<u8>);

/// Reads an answer as it arrives.
#[derive(Default)]
struct Reader {
    bytes: Vec<u8>,
    /// Where the rest starts that was not read yet.
    at: usize,
    head: Option<Head>,
    /// The chunks so far, for an answer that is sent in chunks.
    chunks: Vec<u8>,
}

impl Reader {
    /// The answer, once it is complete.
    fn read(&mut self, method: &str, closed: bool) -> Result<Option<Parts>, String> {
        while self.head.is_none() {
            let Some(end) = find(&self.bytes[self.at..], b"\r\n\r\n") else {
                return Ok(None);
            };
            let text = String::from_utf8_lossy(&self.bytes[self.at..self.at + end]).into_owned();
            self.at += end + 4;
            let head = head(&text).ok_or("the answer is not HTTP")?;
            // `100 Continue` comes before the real answer.
            if head.0 >= 200 {
                self.head = Some(head);
            }
        }
        let (status, headers) = self.head.as_ref().expect("just read");
        let header = |name: &str| {
            let found = headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name));
            found.map(|(_, value)| value.trim())
        };
        let rest = &self.bytes[self.at..];
        let body = if method == "HEAD" || matches!(status, 204 | 304) {
            Some(Vec::new())
        } else if header("transfer-encoding").is_some_and(|v| v.eq_ignore_ascii_case("chunked")) {
            match chunks(rest, &mut self.chunks)? {
                (_, true) => Some(std::mem::take(&mut self.chunks)),
                (used, false) => {
                    self.at += used;
                    None
                }
            }
        } else if let Some(length) = header("content-length") {
            let length: usize = length.parse().map_err(|_| "the answer is not HTTP")?;
            rest.get(..length).map(<[u8]>::to_vec)
        } else {
            closed.then(|| rest.to_vec())
        };
        Ok(body.map(|body| (*status, headers.clone(), body)))
    }
}

fn head(text: &str) -> Option<Head> {
    let mut lines = text.split("\r\n");
    let mut first = lines.next()?.split(' ');
    if !first.next()?.starts_with("HTTP/1.") {
        return None;
    }
    let status = first.next()?.parse().ok()?;
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_owned(), value.trim().to_owned()))
        .collect();
    Some((status, headers))
}

/// Move the whole chunks at the start of `bytes` to `out`. Returns how many
/// bytes that used, and whether the last chunk was among them.
fn chunks(bytes: &[u8], out: &mut Vec<u8>) -> Result<(usize, bool), String> {
    let mut at = 0;
    loop {
        let Some(end) = find(&bytes[at..], b"\r\n") else {
            return Ok((at, false));
        };
        let line = String::from_utf8_lossy(&bytes[at..at + end]);
        let size = line.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size, 16)
            .ok()
            .filter(|size| *size <= MAX_ANSWER)
            .ok_or("the answer has a broken chunk")?;
        if size == 0 {
            return Ok((at, true));
        }
        let start = at + end + 2;
        let Some(chunk) = bytes.get(start..start + size) else {
            return Ok((at, false));
        };
        if bytes.len() < start + size + 2 {
            return Ok((at, false));
        }
        out.extend(chunk);
        at = start + size + 2;
    }
}

fn find(bytes: &[u8], wanted: &[u8]) -> Option<usize> {
    bytes.windows(wanted.len()).position(|part| part == wanted)
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    /// Send a request to a server that answers with these parts.
    fn ask(method: &str, parts: &'static [&'static str]) -> (Result<Answer, String>, String) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 4096];
            let count = stream.read(&mut buffer).unwrap();
            for part in parts {
                stream.write_all(part.as_bytes()).unwrap();
                thread::sleep(Duration::from_millis(20));
            }
            String::from_utf8_lossy(&buffer[..count]).into_owned()
        });
        let headers = [("X-Shop".to_owned(), "tea".to_owned())];
        let request = Request {
            method,
            path: "/orders?id=5",
            headers: &headers,
            body: (method == "POST").then_some("{}"),
        };
        let answer = Local::new(port).send(&request, Duration::from_secs(5));
        (answer, server.join().unwrap())
    }

    #[test]
    fn reads_answers_of_every_length() {
        let body = |parts| ask("GET", parts).0.unwrap().body;
        assert_eq!(
            body(&["HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nte", "a 1!"]),
            b"tea 1"
        );
        assert_eq!(
            body(&[
                "HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nte",
                "a\r\nB;x=1\r\n and coffee\r\n0",
                "\r\n\r\n",
            ]),
            b"tea and coffee"
        );
        assert_eq!(body(&["HTTP/1.0 200 OK\r\n\r\nte", "a"]), b"tea");
    }

    #[test]
    fn sends_what_was_asked() {
        let (answer, sent) = ask(
            "POST",
            &["HTTP/1.1 201 Created\r\nX-Id: 7\r\nContent-Length: 0\r\n\r\n"],
        );
        let answer = answer.unwrap();
        assert_eq!((answer.status, answer.header("x-id")), (201, Some("7")));
        assert!(
            sent.starts_with("POST /orders?id=5 HTTP/1.1\r\nHost: localhost:"),
            "{sent}"
        );
        assert!(sent.contains("\r\nX-Shop: tea\r\n") && sent.contains("\r\nContent-Length: 2\r\n"));
        assert!(sent.ends_with("\r\n\r\n{}"), "{sent}");
    }

    #[test]
    fn says_why_there_is_no_answer() {
        assert!(ask("GET", &[]).0.unwrap_err().contains("without an answer"));
        let short = ask("GET", &["HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\ntea"]);
        assert!(short.0.unwrap_err().contains("in the middle"));
        assert!(
            ask("GET", &["SSH-2.0\r\n\r\n"])
                .0
                .unwrap_err()
                .contains("not HTTP")
        );
    }

    #[test]
    fn accepts_only_this_computer() {
        let read = |url: &str| Local::parse(url).map(|l| (l.host, l.port, l.path));
        let local = |host: &str, port, path: &str| Ok((host.to_owned(), port, path.to_owned()));
        assert_eq!(read("http://localhost:3000/"), local("localhost", 3000, ""));
        assert_eq!(
            read("http://127.0.0.1/shop/"),
            local("127.0.0.1", 80, "/shop")
        );
        assert_eq!(read("http://[::1]:81"), local("[::1]", 81, ""));
        assert_eq!(read("http://0.0.0.0:8000"), local("localhost", 8000, ""));
        for url in [
            "https://localhost",
            "http://example.com",
            "http://localhost.example.com",
            "http://127.0.0.1@example.com",
            "http://10.0.0.1:3000",
            "http://localhost:0",
            "localhost:3000",
        ] {
            assert!(read(url).is_err(), "{url}");
        }
    }
}
