use serial_test::serial;

#[test]
#[serial]
fn test_offline_toggle() {
    assert!(!lvm::core::http::is_offline());

    lvm::core::http::set_offline(true);
    assert!(lvm::core::http::is_offline());

    lvm::core::http::set_offline(false);
    assert!(!lvm::core::http::is_offline());
}

#[test]
#[serial]
fn test_parallel_downloads_toggle() {
    lvm::core::http::set_parallel_downloads(true);
    lvm::core::http::set_parallel_downloads(false);
}

// ─── fetch_with_cache ───

/// Write `content` to `path` and force its mtime to `time` (needed because a
/// freshly-created file may not be considered "older" than the TTL).
fn write_cache_file(path: &std::path::Path, content: &str, mtime: std::time::SystemTime) {
    std::fs::write(path, content).unwrap();
    let f = std::fs::File::options().write(true).open(path).unwrap();
    f.set_modified(mtime).unwrap();
}

#[test]
fn test_fetch_with_cache_hit_does_not_call_fetch_fn() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache.txt");
    // Fresh cache (mtime = now) → should be served from disk.
    write_cache_file(&cache, "cached-value", std::time::SystemTime::now());

    let result = lvm::core::http::fetch_with_cache(&cache, || {
        panic!("fetch_fn should NOT be called on a cache hit")
    });
    assert_eq!(result.unwrap(), "cached-value");
}

#[test]
fn test_fetch_with_cache_stale_refreshes_and_writes() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache.txt");
    let past = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    write_cache_file(&cache, "stale", past);

    let result = lvm::core::http::fetch_with_cache(&cache, || Ok("fresh".to_string())).unwrap();
    assert_eq!(result, "fresh");
    // Cache file was refreshed.
    assert_eq!(std::fs::read_to_string(&cache).unwrap(), "fresh");
}

#[test]
fn test_fetch_with_cache_ttl_custom() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache.txt");
    // 10 minutes old: within a 1-hour TTL (cache hit) but outside a 5-minute TTL.
    let past = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
    write_cache_file(&cache, "old", past);

    let ttl = std::time::Duration::from_secs(3600);
    let hit = lvm::core::http::fetch_with_cache_ttl(&cache, ttl, || {
        panic!("should hit cache within TTL")
    })
    .unwrap();
    assert_eq!(hit, "old");

    let ttl_short = std::time::Duration::from_secs(60);
    let miss =
        lvm::core::http::fetch_with_cache_ttl(&cache, ttl_short, || Ok("new".to_string())).unwrap();
    assert_eq!(miss, "new");
}

// ─── download: 416 handling (Bug3 regression) ───

/// Spawn a one-shot TCP server that responds with the given status line.
fn serve_once(status_line: &str) -> std::net::SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let status_line = status_line.to_owned(); // owned for 'static move
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            use std::io::{Read, Write};
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf);
            let resp = format!("{status_line}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    addr
}

#[test]
#[serial]
fn test_download_416_does_not_truncate_existing_file() {
    lvm::core::http::set_offline(false);
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("file.bin");
    let original = b"existing-complete-data";
    std::fs::write(&dest, original).unwrap();

    let addr = serve_once("HTTP/1.1 416 Range Not Satisfiable");
    let result = lvm::core::http::download(&format!("http://{addr}/file.bin"), &dest, false);

    // Bug3: a 416 (file already complete) must not truncate the file.
    assert!(result.is_ok());
    assert_eq!(std::fs::read(&dest).unwrap(), original);
}

#[test]
#[serial]
fn test_download_offline_mode() {
    lvm::core::http::set_offline(true);
    let dir = tempfile::tempdir().unwrap();

    // File exists → Ok in offline mode.
    let dest = dir.path().join("cached.bin");
    std::fs::write(&dest, b"data").unwrap();
    assert!(lvm::core::http::download("http://example.invalid/x", &dest, false).is_ok());

    // File missing → error in offline mode.
    let missing = dir.path().join("missing.bin");
    assert!(lvm::core::http::download("http://example.invalid/x", &missing, false).is_err());

    lvm::core::http::set_offline(false);
}

// ─── download: full body / resume / install ───

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

type Served = (String, Vec<(String, String)>, Vec<u8>);

/// One-shot HTTP server answering each request with the next canned response.
/// Returns the address, the captured raw requests, and the join handle.
fn serve_sequence(
    responses: Vec<Served>,
) -> (
    std::net::SocketAddr,
    Arc<Mutex<Vec<String>>>,
    std::thread::JoinHandle<()>,
) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&requests);

    let handle = std::thread::spawn(move || {
        for (status, headers, body) in responses {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
            let mut buf = vec![0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            captured
                .lock()
                .unwrap()
                .push(String::from_utf8_lossy(&buf[..n]).into_owned());

            let mut resp = format!("{status}\r\n");
            for (key, value) in headers {
                resp.push_str(&format!("{key}: {value}\r\n"));
            }
            resp.push_str(&format!("Content-Length: {}\r\n", body.len()));
            resp.push_str("Connection: close\r\n\r\n");
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
    });

    (addr, requests, handle)
}

/// Build a gzipped tar containing `dir/file`.
fn tarball(dir: &str, file: &str, content: &[u8]) -> Vec<u8> {
    let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::none());
    let mut tar = tar::Builder::new(encoder);
    let mut header = tar::Header::new_gnu();
    header.set_size(content.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    tar.append_data(&mut header, format!("{dir}/{file}"), content)
        .unwrap();
    let encoder = tar.into_inner().unwrap();
    encoder.finish().unwrap()
}

#[test]
#[serial]
fn test_download_full_body() {
    lvm::core::http::set_offline(false);
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("file.bin");

    let (addr, requests, handle) = serve_sequence(vec![(
        "HTTP/1.1 200 OK".to_string(),
        vec![],
        b"hello".to_vec(),
    )]);
    lvm::core::http::download(&format!("http://{addr}/file.bin"), &dest, false).unwrap();
    handle.join().unwrap();

    assert_eq!(std::fs::read(&dest).unwrap(), b"hello");
    let request = requests.lock().unwrap()[0].to_lowercase();
    assert!(!request.contains("range:"), "{request}");
}

#[test]
#[serial]
fn test_download_resumes_from_existing_bytes() {
    lvm::core::http::set_offline(false);
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("file.bin");
    std::fs::write(&dest, b"abc").unwrap();

    let (addr, requests, handle) = serve_sequence(vec![(
        "HTTP/1.1 206 Partial Content".to_string(),
        vec![],
        b"def".to_vec(),
    )]);
    lvm::core::http::download(&format!("http://{addr}/file.bin"), &dest, false).unwrap();
    handle.join().unwrap();

    assert_eq!(std::fs::read(&dest).unwrap(), b"abcdef");
    let request = requests.lock().unwrap()[0].to_lowercase();
    assert!(request.contains("range: bytes=3-"), "{request}");
}

#[test]
#[serial]
fn test_download_and_install_extracts_into_version_dir() {
    lvm::core::http::set_offline(false);
    let dir = tempfile::tempdir().unwrap();
    let archive = tarball("node-v20.0.0", "hello.txt", b"hi");
    let tar_path = dir.path().join("downloads/node.tar.gz");
    let version_dir = dir.path().join("node/v20.0.0");

    let (addr, _, handle) = serve_sequence(vec![("HTTP/1.1 200 OK".to_string(), vec![], archive)]);
    lvm::core::http::download_and_install(
        &format!("http://{addr}/node.tar.gz"),
        &tar_path,
        "20.0.0",
        &version_dir,
        "Node",
        |_| Ok(()),
    )
    .unwrap();
    handle.join().unwrap();

    assert_eq!(
        std::fs::read_to_string(version_dir.join("hello.txt")).unwrap(),
        "hi"
    );
    assert!(tar_path.exists(), "archive should be cached");
    // No temporary install directory is left behind.
    let leftovers: Vec<_> = std::fs::read_dir(dir.path().join("node"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
        .collect();
    assert!(leftovers.is_empty(), "unexpected temp dirs: {leftovers:?}");
}

#[test]
#[serial]
fn test_download_and_install_replaces_incomplete_version_dir() {
    lvm::core::http::set_offline(false);
    let dir = tempfile::tempdir().unwrap();
    let archive = tarball("node-v20.0.0", "hello.txt", b"hi");
    let tar_path = dir.path().join("downloads/node.tar.gz");
    let version_dir = dir.path().join("node/v20.0.0");
    std::fs::create_dir_all(&version_dir).unwrap();
    std::fs::write(version_dir.join("stale.txt"), b"old").unwrap();

    let (addr, _, handle) = serve_sequence(vec![("HTTP/1.1 200 OK".to_string(), vec![], archive)]);
    lvm::core::http::download_and_install(
        &format!("http://{addr}/node.tar.gz"),
        &tar_path,
        "20.0.0",
        &version_dir,
        "Node",
        |_| Ok(()),
    )
    .unwrap();
    handle.join().unwrap();

    assert!(!version_dir.join("stale.txt").exists());
    assert!(version_dir.join("hello.txt").exists());
}

#[test]
#[serial]
fn test_download_and_install_redownloads_when_cache_is_corrupt() {
    lvm::core::http::set_offline(false);
    let dir = tempfile::tempdir().unwrap();
    let archive = tarball("node-v20.0.0", "hello.txt", b"hi");
    let tar_path = dir.path().join("downloads/node.tar.gz");
    std::fs::create_dir_all(tar_path.parent().unwrap()).unwrap();
    std::fs::write(&tar_path, b"corrupt").unwrap();
    let version_dir = dir.path().join("node/v20.0.0");

    let expected = archive.clone();
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let verify = |path: &std::path::Path| -> anyhow::Result<()> {
        if calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            anyhow::bail!("corrupted archive");
        }
        assert_eq!(std::fs::read(path).unwrap(), expected);
        Ok(())
    };

    let (addr, requests, handle) =
        serve_sequence(vec![("HTTP/1.1 200 OK".to_string(), vec![], archive)]);
    lvm::core::http::download_and_install(
        &format!("http://{addr}/node.tar.gz"),
        &tar_path,
        "20.0.0",
        &version_dir,
        "Node",
        verify,
    )
    .unwrap();
    handle.join().unwrap();

    assert_eq!(requests.lock().unwrap().len(), 1, "should re-download once");
    assert!(version_dir.join("hello.txt").exists());
}
