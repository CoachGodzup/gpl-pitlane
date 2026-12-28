//! Downloads a file and accepts it only if its SHA-256 is the expected one.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::error::{GplError, Result};

/// Refuse anything larger: no known patch comes close.
const MAX_SIZE: u64 = 512 * 1024 * 1024;

/// Make sure `target` holds the file with this SHA-256, downloading it if needed.
pub(super) fn fetch(url: &str, sha256: &str, target: &Path) -> Result<()> {
    if target.exists() && file_sha256(target)?.eq_ignore_ascii_case(sha256) {
        return Ok(());
    }

    // Write to a temporary name: `target` only ever holds a verified file.
    let partial = target.with_extension("part");
    let result = download(url, &partial).and_then(|()| {
        let actual = file_sha256(&partial)?;
        if !actual.eq_ignore_ascii_case(sha256) {
            return Err(GplError::Download(format!(
                "Checksum mismatch for {url}: expected {sha256}, got {actual}"
            )));
        }
        std::fs::rename(&partial, target)?;
        Ok(())
    });
    if result.is_err() {
        // Best effort: the original error matters more.
        let _ = std::fs::remove_file(&partial);
    }
    result
}

fn download(url: &str, target: &Path) -> Result<()> {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .build()
        .new_agent();

    let mut response = agent
        .get(url)
        .call()
        .map_err(|e| GplError::Download(format!("{url}: {e}")))?;
    let mut body = response.body_mut().with_config().limit(MAX_SIZE).reader();
    let mut file = File::create(target)?;
    std::io::copy(&mut body, &mut file).map_err(|e| GplError::Download(format!("{url}: {e}")))?;
    file.flush()?;
    Ok(())
}

pub(super) fn file_sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(hex::encode(hasher.finalize()));
        }
        hasher.update(&buffer[..read]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Serve `body` once on a local port and return its URL.
    fn serve_once(body: &'static [u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/patch.zip", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let _ = stream.read(&mut request).unwrap();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(body).unwrap();
        });
        url
    }

    #[test]
    fn keeps_a_file_with_the_right_checksum() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("file");
        let sha256 = hex::encode(Sha256::digest(b"good"));
        fetch(&serve_once(b"good"), &sha256, &target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"good");
    }

    #[test]
    fn discards_a_file_with_the_wrong_checksum() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("file");
        let sha256 = hex::encode(Sha256::digest(b"good"));
        let error = fetch(&serve_once(b"tampered"), &sha256, &target).unwrap_err();
        assert!(error.to_string().contains("Checksum mismatch"));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
