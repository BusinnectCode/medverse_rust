#![allow(dead_code)]
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

pub const ID: &str = "11111111-2222-3333-4444-555555555555";

pub const BLOG: &str = r#"{"id":"11111111-2222-3333-4444-555555555555","title":"T","slug":"t","body":"B","category":"GUIDE","summary":"","cover":null,"is_featured":false,"status":"DRAFT","created_at":"2026-12-01T00:00:00","published_at":"2026-12-01T00:00:00","vote_count":2}"#;
pub const HOOK: &str = r#"{"id":"11111111-2222-3333-4444-555555555555","name":"n","url":"https://x.test","event_types":["COMMENT_CREATED"],"is_active":true,"created_at":"2026-12-01T00:00:00Z"}"#;

/// The answer of a paginated list with one row.
pub fn page(row: &str) -> String {
    format!(r#"{{"list":[{row}],"total_list":1,"total_pages":1}}"#)
}

/// One-shot HTTP server: answers once with the given status and body, and sends back the raw request it saw.
pub fn mock(status: u16, body: String) -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut data = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let n = s.read(&mut buf).unwrap();
            data.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&data).to_string();
            if let Some(i) = text.find("\r\n\r\n") {
                let len = text[..i]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length: ")
                            .map(|v| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if data.len() >= i + 4 + len {
                    break;
                }
            }
            if n == 0 {
                break;
            }
        }
        tx.send(String::from_utf8_lossy(&data).to_string()).unwrap();
        let _ = write!(s, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    });
    (format!("http://{addr}"), rx)
}
