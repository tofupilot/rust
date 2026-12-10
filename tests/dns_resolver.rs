//! `ClientConfig::dns_resolver` reaches both HTTP clients: the API client and
//! the one for presigned attachment URLs.
//!
//! The URLs use a `.test` name no real resolver answers, so a request that
//! reaches the local server proves the configured resolver handled it.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use tofupilot::{ClientConfig, TofuPilot};

/// Resolves every name to the loopback server and counts the lookups.
struct Loopback {
    port: u16,
    lookups: Arc<AtomicUsize>,
}

impl reqwest::dns::Resolve for Loopback {
    fn resolve(&self, _name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        self.lookups.fetch_add(1, Ordering::SeqCst);
        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
        Box::pin(async move { Ok(Box::new(std::iter::once(addr)) as reqwest::dns::Addrs) })
    }
}

/// Plain HTTP server answering every request with `body`.
fn spawn_server(body: &'static [u8]) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                line.clear();
            }
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(body);
        }
    });
    port
}

fn client(port: u16, lookups: &Arc<AtomicUsize>) -> TofuPilot {
    let resolver = Arc::new(Loopback { port, lookups: lookups.clone() });
    TofuPilot::with_config(
        ClientConfig::new("test_api_key")
            .base_url(format!("http://tofupilot.test:{port}"))
            .max_retries(0)
            .dns_resolver(resolver),
    )
}

#[tokio::test]
async fn api_requests_use_the_configured_resolver() {
    let port = spawn_server(br#"{"data":[],"meta":{"has_more":false,"next_cursor":null}}"#);
    let lookups = Arc::new(AtomicUsize::new(0));

    // The body may or may not match the response schema; what matters is
    // that the request got an HTTP answer instead of a connect error.
    let result = client(port, &lookups).procedures().list().send().await;
    if let Err(err) = &result {
        assert!(!format!("{err:?}").to_lowercase().contains("dns"), "{err:?}");
    }
    assert_eq!(lookups.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn presigned_transfers_use_the_configured_resolver() {
    let port = spawn_server(b"attachment");
    let lookups = Arc::new(AtomicUsize::new(0));
    let dest = std::env::temp_dir().join(format!("tofupilot-dns-{}", uuid::Uuid::new_v4()));

    client(port, &lookups)
        .runs()
        .attachments()
        .download(&format!("http://storage.test:{port}/file"), &dest)
        .await
        .expect("download through the configured resolver");

    assert_eq!(std::fs::read(&dest).unwrap(), b"attachment");
    assert_eq!(lookups.load(Ordering::SeqCst), 1);
    let _ = std::fs::remove_file(dest);
}

#[test]
fn debug_output_names_the_resolver_without_details() {
    let lookups = Arc::new(AtomicUsize::new(0));
    let config = ClientConfig::new("k").dns_resolver(Arc::new(Loopback { port: 1, lookups }));
    assert!(format!("{config:?}").contains(r#"dns_resolver: "custom""#));
    assert!(format!("{:?}", ClientConfig::new("k")).contains(r#"dns_resolver: "default""#));
}
