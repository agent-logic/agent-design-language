//! Local static demo assets only. No interpreter, project directory listing,
//! provider connection, writes or general repository-file serving.
use anyhow::{ensure, Context, Result};
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
pub const ASSETS: &[&str] = &[
    "/demos/v0.91.3/five_minute_sprint_console_demo.html",
    "/demos/v0.91.3/five_minute_sprint_console_demo.css",
    "/demos/v0.91.3/five_minute_sprint_console_demo.js",
    "/demos/v0.91.3/starharvest_five_minute_sprint_demo.html",
    "/demos/v0.91.3/starharvest_five_minute_sprint_demo.css",
    "/demos/v0.91.3/starharvest_five_minute_sprint_demo.js",
];
const HEADER_LIMIT: usize = 16 * 1024;
const FILE_LIMIT: u64 = 8 * 1024 * 1024;
const CONNECTION_LIMIT: usize = 16;
fn decode_path(target: &str) -> Option<String> {
    let target = target.split(['?', '#']).next()?;
    if !target.starts_with('/') {
        return None;
    }
    let bytes = target.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3
        } else {
            out.push(bytes[i]);
            i += 1
        }
    }
    let path = String::from_utf8(out).ok()?;
    if path.chars().any(|c| c.is_control()) {
        return None;
    }
    Some(path)
}
fn asset(root: &Path, url: &str) -> Result<Option<Vec<u8>>> {
    if !ASSETS.contains(&url) {
        return Ok(None);
    }
    let mut selected = root.to_owned();
    for part in Path::new(url.trim_start_matches('/')).components() {
        selected.push(part);
        let metadata = match fs::symlink_metadata(&selected) {
            Ok(m) => m,
            Err(_) => return Ok(None),
        };
        if metadata.file_type().is_symlink() {
            return Ok(None);
        }
    }
    let metadata = fs::metadata(&selected)?;
    if !metadata.is_file() {
        return Ok(None);
    }
    ensure!(metadata.len() <= FILE_LIMIT, "demo asset exceeds 8 MiB");
    let file = fs::File::open(&selected)?;
    let mut bytes = vec![];
    file.take(FILE_LIMIT + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= FILE_LIMIT, "demo asset exceeds 8 MiB");
    Ok(Some(bytes))
}
fn write_until(stream: &mut TcpStream, mut bytes: &[u8], deadline: Instant) -> std::io::Result<()> {
    while !bytes.is_empty() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "response deadline",
            ));
        }
        stream.set_write_timeout(Some(remaining))?;
        match stream.write(bytes) {
            Ok(0) => return Err(std::io::ErrorKind::WriteZero.into()),
            Ok(n) => bytes = &bytes[n..],
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
fn response(
    stream: &mut TcpStream,
    code: u16,
    kind: &str,
    body: &[u8],
    head: bool,
    location: Option<&str>,
) -> std::io::Result<()> {
    let reason = match code {
        200 => "OK",
        302 => "Found",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        413 => "Content Too Large",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    };
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut headers=format!("HTTP/1.1 {code} {reason}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n",body.len());
    if let Some(location) = location {
        headers.push_str(&format!("Location: {location}\r\n"));
    }
    if code == 405 {
        headers.push_str("Allow: GET, HEAD\r\n");
    }
    headers.push_str("\r\n");
    write_until(stream, headers.as_bytes(), deadline)?;
    if !head {
        write_until(stream, body, deadline)?;
    }
    stream.flush()?;
    // Half-close the response before bounded draining so unread oversized input
    // does not discard a complete error response through a close-time reset.
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let drain_deadline = Instant::now() + Duration::from_millis(50);
    let mut remaining_bytes = 64 * 1024;
    let mut discard = [0; 1024];
    while remaining_bytes > 0 {
        let remaining = drain_deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        stream.set_read_timeout(Some(remaining))?;
        let length = remaining_bytes.min(discard.len());
        match stream.read(&mut discard[..length]) {
            Ok(0) => break,
            Ok(n) => remaining_bytes -= n,
            Err(_) => break,
        }
    }
    Ok(())
}
fn handle(mut stream: TcpStream, root: &Path, entry: &str) -> std::io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut request = vec![];
    let mut block = [0; 1024];
    let end;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return response(
                &mut stream,
                408,
                "text/plain; charset=utf-8",
                b"Request Timeout\n",
                false,
                None,
            );
        }
        stream.set_read_timeout(Some(remaining))?;
        match stream.read(&mut block) {
            Ok(0) => {
                return response(
                    &mut stream,
                    400,
                    "text/plain; charset=utf-8",
                    b"Bad Request\n",
                    false,
                    None,
                )
            }
            Ok(n) => request.extend_from_slice(&block[..n]),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                continue
            }
            Err(_) => {
                return response(
                    &mut stream,
                    400,
                    "text/plain; charset=utf-8",
                    b"Bad Request\n",
                    false,
                    None,
                )
            }
        }
        if request.len() > HEADER_LIMIT {
            return response(
                &mut stream,
                431,
                "text/plain; charset=utf-8",
                b"Request headers too large\n",
                false,
                None,
            );
        }
        if let Some(index) = request.windows(4).position(|p| p == b"\r\n\r\n") {
            end = index;
            break;
        }
        if let Some(index) = request.windows(2).position(|p| p == b"\n\n") {
            end = index;
            break;
        }
    }
    let Ok(headers) = std::str::from_utf8(&request[..end]) else {
        return response(
            &mut stream,
            400,
            "text/plain; charset=utf-8",
            b"Bad Request\n",
            false,
            None,
        );
    };
    let parts = headers
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>();
    if parts.len() != 3 || !["HTTP/1.0", "HTTP/1.1"].contains(&parts[2]) {
        return response(
            &mut stream,
            400,
            "text/plain; charset=utf-8",
            b"Bad Request\n",
            false,
            None,
        );
    }
    let head = parts[0] == "HEAD";
    if !["GET", "HEAD"].contains(&parts[0]) {
        return response(
            &mut stream,
            405,
            "text/plain; charset=utf-8",
            b"Method Not Allowed\n",
            head,
            None,
        );
    }
    let Some(path) = decode_path(parts[1]) else {
        return response(
            &mut stream,
            400,
            "text/plain; charset=utf-8",
            b"Bad Request\n",
            head,
            None,
        );
    };
    if path == "/" || path == "/demos/v0.91.3/" {
        return response(
            &mut stream,
            302,
            "text/plain; charset=utf-8",
            b"Found\n",
            head,
            Some(entry),
        );
    }
    match asset(root, &path) {
        Ok(Some(bytes)) => {
            let kind = if path.ends_with(".html") {
                "text/html; charset=utf-8"
            } else if path.ends_with(".css") {
                "text/css; charset=utf-8"
            } else {
                "text/javascript; charset=utf-8"
            };
            response(&mut stream, 200, kind, &bytes, head, None)
        }
        Ok(None) => response(
            &mut stream,
            404,
            "text/plain; charset=utf-8",
            b"Not Found\n",
            head,
            None,
        ),
        Err(_) => response(
            &mut stream,
            500,
            "text/plain; charset=utf-8",
            b"Asset unavailable\n",
            head,
            None,
        ),
    }
}
/// A finite connection count is used by owned local tests; zero serves until the
/// foreground process receives its normal termination signal.
pub fn serve(listener: TcpListener, root: &Path, entry: &str, connections: usize) -> Result<()> {
    ensure!(
        listener.local_addr()?.ip().is_loopback(),
        "demo listener must use loopback"
    );
    ensure!(
        ASSETS.contains(&entry) && entry.ends_with(".html"),
        "unknown demo entry"
    );
    let root = Arc::new(root.canonicalize()?);
    ensure!(root.is_dir(), "demo root must be a directory");
    let entry: Arc<str> = entry.into();
    let active = Arc::new(AtomicUsize::new(0));
    let mut handles = vec![];
    for (index, stream) in listener.incoming().enumerate() {
        let mut stream = stream?;
        if active.fetch_add(1, Ordering::AcqRel) >= CONNECTION_LIMIT {
            active.fetch_sub(1, Ordering::AcqRel);
            stream.set_write_timeout(Some(Duration::from_secs(2)))?;
            let _ = response(
                &mut stream,
                503,
                "text/plain; charset=utf-8",
                b"Service Unavailable\n",
                false,
                None,
            );
        } else {
            let active = active.clone();
            let root = root.clone();
            let entry = entry.clone();
            let worker = thread::spawn(move || {
                let _ = handle(stream, &root, &entry);
                active.fetch_sub(1, Ordering::AcqRel);
            });
            if connections > 0 {
                handles.push(worker)
            }
        }
        if connections > 0 && index + 1 >= connections {
            break;
        }
    }
    for handle in handles {
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("demo connection worker failed"))?
    }
    Ok(())
}
pub fn cli(args: &[String]) -> Result<i32> {
    let mut root = super::root();
    let mut port = 43192u16;
    let mut entry = ASSETS[0].to_owned();
    let mut i = 0;
    while i < args.len() {
        let key = &args[i];
        if ["--help", "-h"].contains(&key.as_str()) {
            println!("usage: demo-static-server [--root DIRECTORY] [--port PORT] [--entry PUBLIC_DEMO_URI]\nServes six public demo assets on 127.0.0.1 only.");
            return Ok(0);
        }
        let value = args.get(i + 1).context("missing option value")?;
        match key.as_str() {
            "--root" => root = PathBuf::from(value),
            "--port" => port = value.parse().context("invalid port")?,
            "--entry" => entry = value.clone(),
            _ => anyhow::bail!("unknown option {key}"),
        };
        i += 2
    }
    ensure!(
        ASSETS.contains(&entry.as_str()) && entry.ends_with(".html"),
        "unknown demo entry"
    );
    let root = root.canonicalize()?;
    ensure!(asset(&root, &entry)?.is_some(), "demo entry unavailable");
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))?;
    println!(
        "Serving public demo assets at http://127.0.0.1:{}{entry}",
        listener.local_addr()?.port()
    );
    std::io::stdout().flush()?;
    serve(listener, &root, &entry, 0)?;
    Ok(0)
}
