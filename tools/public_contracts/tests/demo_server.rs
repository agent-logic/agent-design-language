//! PVF: owned ephemeral loopback requests and six public asset bytes only.
//! No browser execution, model/provider call or persistent service.
use adl_public_contracts::{
    demo_server::{serve, ASSETS},
    root,
};
use std::{
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::Path,
    process::Command,
    thread,
    time::Duration,
};
fn start(root: &Path, count: usize) -> (SocketAddr, thread::JoinHandle<anyhow::Result<()>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let root = root.to_owned();
    (
        addr,
        thread::spawn(move || serve(listener, &root, ASSETS[0], count)),
    )
}
fn request(addr: SocketAddr, text: &str) -> Vec<u8> {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(4)))
        .unwrap();
    stream.write_all(text.as_bytes()).unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
    let mut result = vec![];
    if let Err(error) = stream.read_to_end(&mut result) {
        // Oversized requests may close with unread bytes. A reset is accepted
        // only after the complete framed HTTP response has already arrived.
        assert_eq!(error.kind(), std::io::ErrorKind::ConnectionReset);
        let (headers, body) = parts(&result);
        let length = headers
            .lines()
            .find_map(|line| line.strip_prefix("Content-Length: "))
            .unwrap()
            .parse::<usize>()
            .unwrap();
        assert!(body.len() >= if text.starts_with("HEAD ") { 0 } else { length });
    }
    result
}
fn get(addr: SocketAddr, method: &str, path: &str) -> Vec<u8> {
    request(
        addr,
        &format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"),
    )
}
fn parts(bytes: &[u8]) -> (&str, &[u8]) {
    let end = bytes.windows(4).position(|s| s == b"\r\n\r\n").unwrap();
    (
        std::str::from_utf8(&bytes[..end]).unwrap(),
        &bytes[end + 4..],
    )
}
#[test]
fn documented_demo_assets_get_head_queries_and_redirect() {
    let repo = root();
    let (addr, server) = start(&repo, 9);
    for asset in ASSETS {
        let response = get(addr, "GET", asset);
        let (headers, body) = parts(&response);
        assert!(headers.starts_with("HTTP/1.1 200 "));
        assert_eq!(
            body,
            fs::read(repo.join(asset.trim_start_matches('/'))).unwrap()
        );
        let kind = if asset.ends_with(".html") {
            "text/html"
        } else if asset.ends_with(".css") {
            "text/css"
        } else {
            "text/javascript"
        };
        assert!(headers.contains(kind));
    }
    let response = get(addr, "HEAD", ASSETS[0]);
    let (headers, body) = parts(&response);
    assert!(headers.starts_with("HTTP/1.1 200 "));
    assert!(body.is_empty());
    assert!(headers.contains(&format!(
        "Content-Length: {}",
        fs::metadata(repo.join(ASSETS[0].trim_start_matches('/')))
            .unwrap()
            .len()
    )));
    let response = get(addr, "GET", &format!("{}?cache=1", ASSETS[1]));
    assert_eq!(
        parts(&response).1,
        fs::read(repo.join(ASSETS[1].trim_start_matches('/'))).unwrap()
    );
    let response = get(addr, "GET", "/");
    assert!(parts(&response)
        .0
        .contains(&format!("Location: {}", ASSETS[0])));
    server.join().unwrap().unwrap();
}
#[test]
fn unknown_private_paths_encoded_traversal_methods_and_headers_refuse() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("demos/v0.91.3")).unwrap();
    fs::write(
        tmp.path().join(ASSETS[0].trim_start_matches('/')),
        "public fixture",
    )
    .unwrap();
    fs::create_dir(tmp.path().join(".git")).unwrap();
    fs::write(
        tmp.path().join(".git/config"),
        "private fixture must not be served",
    )
    .unwrap();
    let (addr, server) = start(tmp.path(), 7);
    for path in [
        "/.git/config",
        "/demos/v0.91.3/../../.git/config",
        "/demos/v0.91.3/%2e%2e/%2e%2e/.git/config",
        "/unknown",
    ] {
        let response = get(addr, "GET", path);
        assert!(parts(&response).0.starts_with("HTTP/1.1 404 "));
        assert!(!String::from_utf8_lossy(&response).contains("private fixture"));
    }
    assert!(parts(&get(addr, "GET", "/%ZZ"))
        .0
        .starts_with("HTTP/1.1 400 "));
    let response = get(addr, "POST", ASSETS[0]);
    assert!(parts(&response).0.starts_with("HTTP/1.1 405 "));
    assert!(parts(&response).0.contains("Allow: GET, HEAD"));
    let response = request(
        addr,
        &format!(
            "GET / HTTP/1.1\r\nX-Large: {}\r\n\r\n",
            "x".repeat(17 * 1024)
        ),
    );
    assert!(parts(&response).0.starts_with("HTTP/1.1 431 "));
    server.join().unwrap().unwrap();
}
#[test]
#[cfg(unix)]
fn asset_and_parent_aliases_are_not_served() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join("demos/v0.91.3")).unwrap();
    let outside = tmp.path().join("outside");
    fs::write(&outside, "private outside fixture").unwrap();
    symlink(&outside, repo.join(ASSETS[0].trim_start_matches('/'))).unwrap();
    let (addr, server) = start(&repo, 1);
    assert!(parts(&get(addr, "GET", ASSETS[0]))
        .0
        .starts_with("HTTP/1.1 404 "));
    server.join().unwrap().unwrap();
    fs::remove_file(repo.join(ASSETS[0].trim_start_matches('/'))).unwrap();
    fs::remove_dir_all(repo.join("demos")).unwrap();
    let other = tmp.path().join("other");
    fs::create_dir_all(other.join("v0.91.3")).unwrap();
    fs::write(
        other.join("v0.91.3/five_minute_sprint_console_demo.html"),
        "not a public asset root",
    )
    .unwrap();
    symlink(&other, repo.join("demos")).unwrap();
    let (addr, server) = start(&repo, 1);
    assert!(parts(&get(addr, "GET", ASSETS[0]))
        .0
        .starts_with("HTTP/1.1 404 "));
    server.join().unwrap().unwrap();
}
#[test]
fn existing_print_shortcuts_and_cli_refusals_do_not_start_servers() {
    for (script, index) in [
        ("demo_v0913_five_minute_sprint_console.sh", 0),
        ("demo_v0913_starharvest_html_game.sh", 3),
    ] {
        let script = root().join("adl/tools").join(script);
        let out = Command::new("bash")
            .arg(&script)
            .arg("--print-url")
            .env("PORT", "12345")
            .output()
            .unwrap();
        assert!(out.status.success());
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("http://127.0.0.1:12345{}\n", ASSETS[index])
        );
        let out = Command::new("bash")
            .arg(script)
            .arg("--print-path")
            .output()
            .unwrap();
        assert!(out.status.success());
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!(
                "{}\n",
                root()
                    .canonicalize()
                    .unwrap()
                    .join(ASSETS[index].trim_start_matches('/'))
                    .display()
            )
        );
    }
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    for args in [
        vec!["--port", "bad"],
        vec!["--port", "65536"],
        vec!["--entry", "/.git/config"],
        vec!["--root", "missing"],
        vec!["--port"],
    ] {
        assert_eq!(
            Command::new(binary)
                .arg("demo-static-server")
                .args(args)
                .output()
                .unwrap()
                .status
                .code(),
            Some(2)
        );
    }
}
#[test]
fn slowly_arriving_headers_cannot_extend_absolute_deadline() {
    let (addr, server) = start(&root(), 1);
    let started = std::time::Instant::now();
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(4)))
        .unwrap();
    stream.write_all(b"GET / HTTP/1.1\r\nX-Slow: ").unwrap();
    for _ in 0..3 {
        thread::sleep(Duration::from_millis(600));
        if stream.write_all(b"a").is_err() {
            break;
        }
    }
    let mut response = vec![];
    if let Err(error) = stream.read_to_end(&mut response) {
        assert_eq!(error.kind(), std::io::ErrorKind::ConnectionReset);
        assert!(!response.is_empty());
    }
    assert!(parts(&response).0.starts_with("HTTP/1.1 408 "));
    server.join().unwrap().unwrap();
    assert!(
        started.elapsed() < Duration::from_millis(3300),
        "slow input extended overall header deadline"
    );
}
