// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! Fetches a listed source clip at its **original** quality: the exact
//! bytes that were uploaded, never a web preview, never a transcoded
//! `videoplayback` stream, and never an HTML page saved under a `.mp4`
//! name.
//!
//! Google Drive is the common case and does not hand its original bytes
//! to a plain GET of a share link. It answers `uc?export=download&id=...`
//! with a redirect to `drive.usercontent.google.com`, sets cookies on
//! one host that the next host expects, guards larger files with an HTML
//! confirmation form whose `uuid` is fresh on every page load, and
//! serves real problems - quota exceeded, private file, folder link -
//! with HTTP 200 and `text/html`. So this module follows redirects
//! itself with a cookie jar scoped by domain, path and `Secure`, submits
//! Drive's real confirmation form (or reads its download link), and only
//! ever writes non-HTML bodies to a `.part` file.
//!
//! Resumes are strict: partial bytes live in `<tag>.part` beside a small
//! JSON sidecar, and a resume asks `Range: bytes=N-` with `If-Range` on a
//! strong ETag or `Last-Modified`. A server answering `200` to that ask
//! is writing the whole file, so the `.part` is truncated to zero before
//! writing rather than appended to. `416` is checked against
//! `Content-Range`: it is only a finished file when its total equals what
//! is already on disk, and even then the file is verified locally before
//! it is accepted.
//!
//! Nothing is reported as fetched until `verify` has opened it as a real
//! video (the host passes the engine's probe and decoder). A verified
//! download is staged as `<tag>.verified` with a receipt, so a caller
//! that re-asks after a crash places the file without downloading twice.

use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// How a network GET is performed. Given a URL and the headers to send,
/// returns a response whose `body` streams those exact bytes, or an
/// [`HttpError`]. Redirects are **not** followed inside this closure:
/// this module decides them itself so cookies and downgrade checks hold.
pub type HttpGet<'a> = dyn Fn(&str, &[(String, String)]) -> Result<HttpResponse, HttpError> + 'a;

/// Checks that a completed download really is a playable video clip.
pub type VerifyFn<'a> = dyn Fn(&Path) -> Result<(), VerifyError> + 'a;

/// An HTTP response as this module reads it: status, headers and body.
pub struct HttpResponse {
    /// The numeric HTTP status.
    pub status: u16,
    /// The URL that produced this response (before any redirect it asks for).
    pub url: String,
    /// Response headers in wire order, with lowercased names. Repeated
    /// headers (notably `Set-Cookie`) are each kept as their own entry.
    pub headers: Vec<(String, String)>,
    /// The response body.
    pub body: Box<dyn Read + Send + Sync>,
}

impl HttpResponse {
    /// Wraps a `ureq` response, keeping every `Set-Cookie` header separate.
    ///
    /// ureq's `into_reader` calls `read_exact(...).expect(...)` when a
    /// small body ends before its announced `Content-Length`: calling it
    /// here inside `catch_unwind` means a truncated page hands back a
    /// reader that reports `UnexpectedEof` rather than panicking the
    /// worker thread.
    pub fn from_ureq(response: ureq::Response) -> Self {
        let status = response.status();
        let url = response.get_url().to_owned();
        let mut headers = Vec::new();
        for name in response.headers_names() {
            for value in response.all(&name) {
                headers.push((name.to_ascii_lowercase(), value.to_owned()));
            }
        }
        let body =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || response.into_reader()))
                .unwrap_or_else(|_| Box::new(BrokenBody) as Box<dyn Read + Send + Sync>);
        Self {
            status,
            url,
            headers,
            body,
        }
    }

    /// The first value of a header, matched case-insensitively.
    pub fn header(&self, name: &str) -> Option<&str> {
        let wanted = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(held, _)| *held == wanted)
            .map(|(_, value)| value.as_str())
    }

    /// Every value of a header, in order, for `Set-Cookie` or `WWW-Authenticate`.
    pub fn all(&self, name: &str) -> Vec<&str> {
        let wanted = name.to_ascii_lowercase();
        self.headers
            .iter()
            .filter(|(held, _)| *held == wanted)
            .map(|(_, value)| value.as_str())
            .collect()
    }
}

struct BrokenBody;

impl Read for BrokenBody {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "response ended before its Content-Length was received",
        ))
    }
}

/// Why an HTTP GET never produced a response at all.
#[derive(Clone, Debug)]
pub struct HttpError {
    /// What went wrong, in plain words.
    pub message: String,
    /// Whether trying again could succeed (a timeout or reset can; a
    /// certificate failure or a firewall block on this computer cannot).
    pub retryable: bool,
}

/// Why a downloaded file failed the video check.
#[derive(Clone, Debug)]
pub struct VerifyError {
    /// What the probe or decoder found wrong.
    pub message: String,
    /// True when the content itself is corrupt and fresh bytes might fix
    /// it; false for a file that simply is not a video (an image, say),
    /// which re-downloading would fetch unchanged.
    pub redownloadable: bool,
}

impl VerifyError {
    /// A corrupt container or stream that fresh bytes could cure.
    pub fn corrupt(message: String) -> Self {
        Self {
            message,
            redownloadable: true,
        }
    }

    /// Content that is not a video clip; re-downloading it changes nothing.
    pub fn not_video(message: String) -> Self {
        Self {
            message,
            redownloadable: false,
        }
    }
}

/// How a fetch ended without a video.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchFailure {
    /// The caller raised the cancel flag.
    Cancelled,
    /// The download or its verification failed, with the reason.
    Failed(String),
}

/// A verified download, staged beside (never yet named as) the library file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    /// The verified file, whole and closed, inside the staging folder.
    pub staged: PathBuf,
    /// The original filename the server named, when it named one.
    pub remote_filename: Option<String>,
    /// The URL the file bytes came from.
    pub final_url: String,
    /// Exact size in bytes.
    pub bytes: u64,
}

const MAX_ATTEMPTS: u32 = 5;
const MAX_REDIRECTS: usize = 10;
const MAX_PAGE_HOPS: usize = 4;
const MAX_STEPS_PER_ATTEMPT: usize = 24;
const MAX_HTML_BYTES: u64 = 2 * 1024 * 1024;
const PEEK_BYTES: usize = 16 * 1024;
const BUFFER_BYTES: usize = 128 * 1024;
const REPORT_EVERY: u64 = 2 * 1024 * 1024;

const CHROME_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
                         AppleWebKit/537.36 (KHTML, like Gecko) \
                         Chrome/131.0.0.0 Safari/537.36";

const SIGN_IN_MESSAGE: &str = "Google Drive asked for a Google sign-in: this file is private or \
                               restricted to certain accounts. Set sharing to 'Anyone with the link' \
                               (Viewer) and add the link again.";

/// Validates a source link before it joins a channel's pool: must be an
/// `http` or `https` link to a single file, never a Google Drive folder
/// or a native Google Docs/Sheets/Slides document.
pub fn validate_source_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(format!("{trimmed:?} is not an http or https link"));
    }
    let info = url_info(trimmed)?;
    let path = info.path.to_ascii_lowercase();
    if path.contains("/folders/") || path.ends_with("/folders") {
        return Err(
            "a Google Drive folder link holds many files, not one clip: open the video file itself and paste its share link"
                .to_owned(),
        );
    }
    if info.host == "docs.google.com" {
        for kind in [
            "/document/",
            "/spreadsheets/",
            "/presentation/",
            "/forms/",
            "/drawings/",
        ] {
            if path.contains(kind) {
                return Err(
                    "a Google Docs/Sheets/Slides document is not a video file: export it to MP4 and share the MP4 file"
                        .to_owned(),
                );
            }
        }
    }
    if is_drive_host(&info.host) {
        drive_target(trimmed)?;
    }
    Ok(())
}

/// Internal URL facts read through `ureq`'s URL parser (no `url` crate
/// dependency of our own).
struct UrlInfo {
    scheme: String,
    host: String,
    port: Option<u16>,
    path: String,
    query_pairs: Vec<(String, String)>,
}

fn url_info(url: &str) -> Result<UrlInfo, String> {
    let parsed = ureq::get(url)
        .request_url()
        .map_err(|error| format!("not a valid URL ({url}): {error}"))?;
    let scheme = parsed.scheme().to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(format!("{url} is not an http or https URL"));
    }
    let host = parsed.host().to_ascii_lowercase();
    Ok(UrlInfo {
        scheme,
        host,
        port: parsed.port(),
        path: parsed.path().to_owned(),
        query_pairs: parsed
            .query_pairs()
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
    })
}

/// Resolves `target` (absolute or relative) against `base`.
fn join_url(base: &str, target: &str) -> Result<String, String> {
    let parsed = ureq::get(base)
        .request_url()
        .map_err(|error| format!("cannot resolve redirect from {base}: {error}"))?;
    let joined = parsed
        .as_url()
        .join(target)
        .map_err(|error| format!("invalid link {target:?} on {base}: {error}"))?;
    Ok(joined.to_string())
}

fn origin_of(url: &str) -> String {
    let Ok(info) = url_info(url) else {
        return url.to_owned();
    };
    let default_port = (info.scheme == "https" && info.port == Some(443))
        || (info.scheme == "http" && info.port == Some(80));
    match info.port.filter(|_| !default_port) {
        Some(port) => format!("{}://{}:{port}", info.scheme, info.host),
        None => format!("{}://{}", info.scheme, info.host),
    }
}

fn encode_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'.' | b'_' | b'~') {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn fnv1a(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn is_drive_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host == "drive.google.com"
        || host.ends_with(".drive.google.com")
        || host == "drive.usercontent.google.com"
}

fn is_signin_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host == "accounts.google.com" || host.ends_with(".accounts.google.com")
}

#[derive(Clone, Debug, PartialEq)]
struct DriveTarget {
    id: String,
    resource_key: Option<String>,
}

impl DriveTarget {
    fn canonical_url(&self) -> String {
        let mut url = format!(
            "https://drive.google.com/uc?export=download&id={}",
            encode_component(&self.id)
        );
        if let Some(key) = &self.resource_key {
            url.push_str("&resourcekey=");
            url.push_str(&encode_component(key));
        }
        url
    }
}

fn valid_drive_id(id: &str) -> bool {
    id.chars().count() >= 3
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn drive_target(url: &str) -> Result<Option<DriveTarget>, String> {
    let info = url_info(url)?;
    if !is_drive_host(&info.host) {
        return Ok(None);
    }
    if info.path.to_ascii_lowercase().contains("/folders/") {
        return Err(
            "that is a Google Drive folder link, not a single video file: open the video itself and copy its share link"
                .to_owned(),
        );
    }
    let segments: Vec<&str> = info.path.split('/').filter(|s| !s.is_empty()).collect();
    let mut id: Option<String> = None;
    for (index, seg) in segments.iter().enumerate() {
        if *seg == "d"
            && index > 0
            && segments[index - 1] == "file"
            && let Some(next) = segments.get(index + 1)
        {
            id = Some((*next).to_owned());
            break;
        }
    }
    if id.is_none()
        && let Some((_, value)) = info.query_pairs.iter().find(|(k, _)| k == "id")
        && !value.is_empty()
    {
        id = Some(value.clone());
    }
    let Some(id) = id.filter(|value| valid_drive_id(value)) else {
        return Err(
            "could not read a file id from that Google Drive link - open the video file in Drive and use 'Share' -> 'Copy link'"
                .to_owned(),
        );
    };
    let resource_key = info
        .query_pairs
        .iter()
        .find(|(k, _)| k == "resourcekey")
        .map(|(_, v)| v.clone())
        .filter(|v| !v.is_empty());
    Ok(Some(DriveTarget { id, resource_key }))
}

#[derive(Clone, Debug)]
struct Cookie {
    name: String,
    value: String,
    domain: String,
    path: String,
    secure: bool,
    host_only: bool,
}

#[derive(Default)]
struct CookieJar {
    cookies: Vec<Cookie>,
}

impl CookieJar {
    fn store(&mut self, set_cookie: &str, from_url: &str) {
        let Ok(from) = url_info(from_url) else {
            return;
        };
        let mut parts = set_cookie.split(';');
        let Some(first) = parts.next() else {
            return;
        };
        let Some((name, value)) = first.split_once('=') else {
            return;
        };
        let name = name.trim().to_owned();
        if name.is_empty() || name.chars().any(|c| c.is_control() || c == ';') {
            return;
        }
        let mut domain = from.host.clone();
        let mut host_only = true;
        let mut path = default_cookie_path(&from.path);
        let mut secure = false;
        let mut remove = false;
        for attr in parts {
            let attr = attr.trim();
            let (key, val) = match attr.split_once('=') {
                Some((k, v)) => (k.trim().to_ascii_lowercase(), v.trim().trim_matches('"')),
                None => (attr.to_ascii_lowercase(), ""),
            };
            match key.as_str() {
                "domain" if !val.is_empty() => {
                    let want = val.trim_start_matches('.').to_ascii_lowercase();
                    let host_match = from.host == want || from.host.ends_with(&format!(".{want}"));
                    if host_match && !want.is_empty() {
                        domain = want;
                        host_only = false;
                    } else {
                        // Never accept a cookie for a domain the answering
                        // host does not belong to.
                        return;
                    }
                }
                "path" if val.starts_with('/') => path = val.to_owned(),
                "secure" => secure = true,
                "max-age" => {
                    if let Ok(seconds) = val.parse::<i64>()
                        && seconds <= 0
                    {
                        remove = true;
                    }
                }
                _ => {}
            }
        }
        self.cookies
            .retain(|c| !(c.name == name && c.domain == domain && c.path == path));
        if !remove {
            self.cookies.push(Cookie {
                name,
                value: value.to_owned(),
                domain,
                path,
                secure,
                host_only,
            });
        }
    }

    fn header_for(&self, url: &str) -> Option<String> {
        let info = url_info(url).ok()?;
        let mut matching: Vec<&Cookie> = self
            .cookies
            .iter()
            .filter(|cookie| {
                if cookie.secure && info.scheme != "https" {
                    return false;
                }
                let domain_ok = if cookie.host_only {
                    info.host == cookie.domain
                } else {
                    info.host == cookie.domain
                        || info.host.ends_with(&format!(".{}", cookie.domain))
                };
                if !domain_ok {
                    return false;
                }
                if !info.path.starts_with(&cookie.path) {
                    return false;
                }
                cookie.path.ends_with('/')
                    || info.path.len() == cookie.path.len()
                    || info.path.as_bytes().get(cookie.path.len()) == Some(&b'/')
            })
            .collect();
        matching.sort_by_key(|c| std::cmp::Reverse(c.path.len()));
        if matching.is_empty() {
            return None;
        }
        Some(
            matching
                .into_iter()
                .map(|c| format!("{}={}", c.name, c.value))
                .collect::<Vec<_>>()
                .join("; "),
        )
    }
}

fn default_cookie_path(path: &str) -> String {
    if !path.starts_with('/') {
        return "/".to_owned();
    }
    match path.rfind('/') {
        Some(0) | None => "/".to_owned(),
        Some(slash) => path[..slash].to_owned(),
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
struct PartialMeta {
    url: String,
    #[serde(default)]
    total: Option<u64>,
    #[serde(default)]
    etag: Option<String>,
    #[serde(default)]
    last_modified: Option<String>,
    #[serde(default)]
    remote_filename: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct VerifiedMark {
    url: String,
    bytes: u64,
    remote_filename: Option<String>,
    final_url: String,
}

fn strong_etag(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("w/")) {
        return None;
    }
    Some(value.to_owned())
}

fn read_meta(path: &Path, url: &str) -> PartialMeta {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<PartialMeta>(&bytes).ok())
        .filter(|meta| meta.url == url)
        .unwrap_or_else(|| PartialMeta {
            url: url.to_owned(),
            ..PartialMeta::default()
        })
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    let mut temp_name = path.as_os_str().to_os_string();
    temp_name.push(format!(".tmp.{}", std::process::id()));
    let temp = PathBuf::from(temp_name);
    std::fs::write(&temp, &bytes)
        .map_err(|error| format!("could not write {}: {error}", temp.display()))?;
    replace_file(&temp, path).map_err(|error| {
        let _ = std::fs::remove_file(&temp);
        format!("could not replace {}: {error}", path.display())
    })
}

fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(first) => {
            if to.exists() {
                std::fs::remove_file(to)?;
                std::fs::rename(from, to)
            } else {
                Err(first)
            }
        }
    }
}

fn reset_partial_file(part: &Path, meta_path: &Path, url: &str) -> Result<(), String> {
    if part.exists() {
        std::fs::remove_file(part)
            .map_err(|error| format!("could not reset partial file {}: {error}", part.display()))?;
    }
    let meta = PartialMeta {
        url: url.to_owned(),
        ..PartialMeta::default()
    };
    write_json_atomic(meta_path, &meta)
}

/// The staging name stem for one source `key` and `url`.
///
/// Two sources sharing an id, or one source whose link changed, never
/// collide on the same partial file: the URL's hash rides in the name.
pub fn staging_key(key: &str, url: &str) -> String {
    let clean: String = key
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .take(64)
        .collect();
    let clean = clean.trim_matches('-');
    let prefix = if clean.is_empty() { "source" } else { clean };
    format!("{prefix}-{:016x}", fnv1a(url))
}

/// Removes the staging files for `key` and `url` (partial body, sidecar
/// and verified copy/receipt).
pub fn discard_staging(staging_dir: &Path, key: &str, url: &str) {
    let tag = staging_key(key, url);
    for suffix in ["part", "json", "verified", "verified.json"] {
        let _ = std::fs::remove_file(staging_dir.join(format!("{tag}.{suffix}")));
    }
}

fn clean_basename(name: &str) -> Option<String> {
    let base = name
        .trim()
        .trim_matches('"')
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .trim()
        .to_owned();
    if base.is_empty() || base == "." || base == ".." || base.chars().any(|c| c.is_control()) {
        return None;
    }
    Some(base)
}

fn extension_of_last(last: &str) -> Option<String> {
    let extension = last.rsplit_once('.')?.1;
    if (1..=5).contains(&extension.len()) && extension.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Some(extension.to_ascii_lowercase());
    }
    None
}

fn extension_of_name(name: &str) -> Option<String> {
    let last = name.rsplit(['/', '\\']).next().unwrap_or(name);
    extension_of_last(last)
}

/// The extension a link's own path ends in, one to five letters or
/// digits, lowercased. `None` when the path names no extension.
pub fn extension_of(url: &str) -> Option<String> {
    let path = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    let path = path.split(['?', '#']).next().unwrap_or(path);
    extension_of_last(path.rsplit('/').next().unwrap_or_default())
}

fn clean_id(id: &str) -> String {
    let clean: String = id
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    if clean.is_empty() {
        "clip".to_owned()
    } else {
        clean
    }
}

fn sanitize_stem(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '-'
            }
        })
        .collect();
    let name = name.trim_matches('-').chars().take(48).collect::<String>();
    let name = name.trim_matches('-').to_owned();
    if name.is_empty() {
        "clip".to_owned()
    } else {
        name
    }
}

fn stem_of_filename(name: &str) -> Option<String> {
    let base = clean_basename(name)?;
    let stem = match base.rfind('.') {
        Some(dot) if dot > 0 => &base[..dot],
        _ => base.as_str(),
    };
    let stem = stem.trim_end_matches([' ', '.']);
    (!stem.is_empty()).then(|| stem.to_owned())
}

/// The title a server filename carries: its basename without extension,
/// trimmed, at most 120 characters. `None` when nothing readable remains.
pub fn remote_title(remote_filename: &str) -> Option<String> {
    let stem = stem_of_filename(remote_filename)?;
    Some(stem.chars().take(120).collect())
}

/// The pool's conventional file name for a source (`name-id.ext`), with
/// the link's own extension when it carries one.
pub fn file_name(name: &str, id: &str, url: &str) -> String {
    let stem = sanitize_stem(name);
    let id = clean_id(id);
    match extension_of(url) {
        Some(extension) => format!("{stem}-{id}.{extension}"),
        None => format!("{stem}-{id}"),
    }
}

/// Where a verified clip lands in the library once the server's own
/// filename and final URL are known: keeps a person's explicit name,
/// uses the server's own extension (Drive's `Content-Disposition`
/// carries `.mp4` where a share link has none), and never carries
/// directory parts.
pub fn target_file_name(
    source_name: &str,
    id: &str,
    url: &str,
    remote_filename: Option<&str>,
    final_url: &str,
) -> String {
    let auto = is_auto_name(source_name, url);
    let stem = match remote_filename.filter(|_| auto).and_then(stem_of_filename) {
        Some(remote_stem) => sanitize_stem(&remote_stem),
        None => sanitize_stem(source_name),
    };
    let extension = remote_filename
        .and_then(extension_of_name)
        .or_else(|| extension_of(final_url))
        .or_else(|| extension_of(url));
    let id = clean_id(id);
    match extension {
        Some(extension) => format!("{stem}-{id}.{extension}"),
        None => format!("{stem}-{id}"),
    }
}

/// A fallback name for a clip whose person gave none: for Google Drive
/// `"Drive "` plus the first six characters of the file's id (never
/// `"view"`), otherwise the last file word of the link or its host.
pub fn derived_name(url: &str) -> String {
    if let Ok(info) = url_info(url) {
        if is_drive_host(&info.host) {
            return match drive_target(url) {
                Ok(Some(target)) => {
                    let prefix: String = target.id.chars().take(6).collect();
                    format!("Drive {prefix}")
                }
                _ => info.host.clone(),
            };
        }
        let trimmed = info.path.trim_end_matches('/');
        let last = trimmed.rsplit('/').next().unwrap_or_default();
        let stem = last.rsplit_once('.').map(|(s, _)| s).unwrap_or(last);
        if stem.chars().count() >= 3 {
            return stem.to_owned();
        }
        return info.host;
    }
    let host = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    host.split('/').next().unwrap_or(host).to_owned()
}

/// Whether `name` is one this app derived from the link (or an old
/// build's generic Drive name such as `"view"`), rather than typed by a
/// person.
pub fn is_auto_name(name: &str, url: &str) -> bool {
    let name = name.trim();
    if name == derived_name(url) {
        return true;
    }
    let is_drive = url_info(url)
        .map(|info| is_drive_host(&info.host))
        .unwrap_or(false);
    is_drive
        && matches!(
            name.to_ascii_lowercase().as_str(),
            "view" | "open" | "uc" | "download" | "drive"
        )
}

fn slice_at(text: &str, from: usize, to: usize) -> &str {
    let len = text.len();
    let mut a = from.min(len);
    let mut b = to.min(len).max(a);
    while a > 0 && !text.is_char_boundary(a) {
        a -= 1;
    }
    while b > a && !text.is_char_boundary(b) {
        b -= 1;
    }
    &text[a..b]
}

fn bytes_slice(bytes: &[u8], from: usize, to: usize) -> &[u8] {
    bytes.get(from..to).unwrap_or(&[])
}

fn find_ci_from(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from >= haystack.len() {
        return None;
    }
    haystack[from..]
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle))
        .map(|offset| from + offset)
}

fn tag_end(bytes: &[u8], from: usize) -> Option<usize> {
    let mut quote: Option<u8> = None;
    for (index, &byte) in bytes.iter().enumerate().skip(from) {
        match quote {
            Some(q) if byte == q => quote = None,
            Some(_) => {}
            None if byte == b'"' || byte == b'\'' => quote = Some(byte),
            None if byte == b'>' => return Some(index),
            None => {}
        }
    }
    None
}

fn attrs_of_tag(tag: &str) -> Vec<(String, String)> {
    let bytes = tag.as_bytes();
    let mut i = 1;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
        i += 1;
    }
    let mut out: Vec<(String, String)> = Vec::new();
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'>' {
            break;
        }
        let start = i;
        while i < bytes.len()
            && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_' | b':'))
        {
            i += 1;
        }
        if i == start {
            i += 1;
            continue;
        }
        let name = String::from_utf8_lossy(bytes_slice(bytes, start, i)).to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let quote = bytes[i];
                i += 1;
                let vstart = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                value = String::from_utf8_lossy(bytes_slice(bytes, vstart, i)).into_owned();
                if i < bytes.len() {
                    i += 1;
                }
            } else {
                let vstart = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                value = String::from_utf8_lossy(bytes_slice(bytes, vstart, i)).into_owned();
            }
        }
        if !out.iter().any(|(held, _)| held == &name) {
            out.push((name, unescape_html(&value)));
        }
    }
    out
}

fn attr(attrs: &[(String, String)], name: &str) -> Option<String> {
    attrs
        .iter()
        .find(|(held, _)| held == name)
        .map(|(_, value)| value.clone())
}

fn unescape_html(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'&' {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        let mut semi = None;
        for (j, &byte) in bytes
            .iter()
            .enumerate()
            .take((i + 34).min(bytes.len()))
            .skip(i + 1)
        {
            if byte == b';' {
                semi = Some(j);
                break;
            }
            if byte.is_ascii_whitespace() || byte == b'&' || byte == b'<' {
                break;
            }
        }
        let Some(end) = semi else {
            out.push(b'&');
            i += 1;
            continue;
        };
        let body = &bytes[i + 1..end];
        let replacement: Option<Vec<u8>> = match body {
            b"amp" => Some(b"&".to_vec()),
            b"quot" => Some(b"\"".to_vec()),
            b"apos" | b"#39" => Some(b"'".to_vec()),
            b"lt" => Some(b"<".to_vec()),
            b"gt" => Some(b">".to_vec()),
            b"nbsp" => Some(b" ".to_vec()),
            _ => {
                if let Some(num) = body.strip_prefix(b"#") {
                    let parsed = if let Some(hex) =
                        num.strip_prefix(b"x").or_else(|| num.strip_prefix(b"X"))
                    {
                        std::str::from_utf8(hex)
                            .ok()
                            .and_then(|h| u32::from_str_radix(h, 16).ok())
                    } else {
                        std::str::from_utf8(num)
                            .ok()
                            .and_then(|d| d.parse::<u32>().ok())
                    };
                    parsed
                        .and_then(char::from_u32)
                        .filter(|c| *c != '\0')
                        .map(|c| {
                            let mut buf = [0u8; 4];
                            c.encode_utf8(&mut buf).as_bytes().to_vec()
                        })
                } else {
                    None
                }
            }
        };
        match replacement {
            Some(rep) => {
                out.extend_from_slice(&rep);
                i = end + 1;
            }
            None => {
                out.push(b'&');
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn strip_tags(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut in_tag = false;
    for &b in bytes {
        if b == b'<' {
            in_tag = true;
        } else if b == b'>' {
            in_tag = false;
        } else if !in_tag {
            out.push(b);
        }
    }
    String::from_utf8_lossy(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn looks_like_html(head: &[u8]) -> bool {
    let mut rest = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(head);
    loop {
        rest = rest
            .iter()
            .position(|b| !b.is_ascii_whitespace())
            .map(|first| &rest[first..])
            .unwrap_or(rest);
        if rest.starts_with(b"<!--")
            && let Some(close) = find_ci_from(rest, b"-->", 4)
        {
            rest = &rest[close + 3..];
            continue;
        }
        break;
    }
    let head: Vec<u8> = rest
        .iter()
        .take(512)
        .map(|b| b.to_ascii_lowercase())
        .collect();
    [
        b"<!doctype html".as_slice(),
        b"<html",
        b"<head",
        b"<body",
        b"<title",
        b"<form",
        b"<meta",
    ]
    .iter()
    .any(|marker| head.starts_with(marker))
}

fn page_title(html: &str) -> Option<String> {
    let bytes = html.as_bytes();
    let open = find_ci_from(bytes, b"<title", 0)?;
    let start = tag_end(bytes, open + 6)? + 1;
    let close = find_ci_from(bytes, b"</title>", start)?;
    let inner = slice_at(html, start, close);
    let title = unescape_html(&strip_tags(inner));
    let title = title.trim();
    (!title.is_empty()).then(|| title.chars().take(200).collect())
}

fn read_html(
    reader: &mut BufReader<Box<dyn Read + Send + Sync>>,
    cancel: &AtomicBool,
) -> Result<String, Stop> {
    let mut bytes: Vec<u8> = Vec::new();
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        reader.take(MAX_HTML_BYTES + 1).read_to_end(&mut bytes)
    }));
    if cancel.load(Ordering::Relaxed) {
        return Err(Stop::Cancelled);
    }
    match read {
        Ok(Ok(_)) => {
            if bytes.len() as u64 > MAX_HTML_BYTES {
                return Err(Stop::permanent(
                    "the download page is unexpectedly large".to_owned(),
                ));
            }
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        }
        _ => Err(Stop::transient(
            "the connection dropped while reading a download page".to_owned(),
            false,
        )),
    }
}

fn peek_head(reader: &mut BufReader<Box<dyn Read + Send + Sync>>) -> Result<Vec<u8>, String> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        reader
            .fill_buf()
            .map(|buffer| buffer[..buffer.len().min(PEEK_BYTES)].to_vec())
    }));
    match result {
        Ok(Ok(bytes)) => Ok(bytes),
        Ok(Err(error)) => Err(format!("could not read the response body: {error}")),
        Err(_) => Err("response stream ended before its announced length".to_owned()),
    }
}

fn percent_decode_strict(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn param_value(header: &str, param: &str) -> Option<String> {
    let bytes = header.as_bytes();
    let needle = format!("{param}=");
    let mut from = 0;
    while let Some(pos) = find_ci_from(bytes, needle.as_bytes(), from) {
        let boundary_ok = pos == 0 || matches!(bytes[pos - 1], b';' | b' ' | b'\t');
        from = pos + needle.len();
        if !boundary_ok {
            continue;
        }
        let mut i = pos + needle.len();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
            let q = bytes[i];
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != q {
                i += 1;
            }
            return Some(String::from_utf8_lossy(bytes_slice(bytes, start, i)).into_owned());
        }
        let start = i;
        while i < bytes.len() && bytes[i] != b';' {
            i += 1;
        }
        return Some(
            String::from_utf8_lossy(bytes_slice(bytes, start, i))
                .trim()
                .to_owned(),
        );
    }
    None
}

fn filename_from_disposition(header: &str) -> Option<String> {
    if let Some(encoded) = param_value(header, "filename*") {
        let raw = encoded
            .split_once("''")
            .map(|(_, rest)| rest)
            .unwrap_or(&encoded);
        let decoded = percent_decode_strict(raw);
        if let Some(clean) = clean_basename(&decoded) {
            return Some(clean);
        }
    }
    param_value(header, "filename").and_then(|value| clean_basename(&value))
}

fn extract_page_filename(html: &str) -> Option<String> {
    let bytes = html.as_bytes();
    let mut pos = 0;
    while let Some(open) = find_ci_from(bytes, b"<input", pos) {
        let Some(end) = tag_end(bytes, open + 6) else {
            break;
        };
        pos = end + 1;
        let attrs = attrs_of_tag(slice_at(html, open, end + 1));
        if attr(&attrs, "name").is_some_and(|n| n.eq_ignore_ascii_case("filename"))
            && let Some(value) = attr(&attrs, "value").and_then(|v| clean_basename(&v))
        {
            return Some(value);
        }
    }
    // Drive's confirmation pages carry "<filename> - Google Drive" in
    // their title; never mistake an error page's own title for a file.
    let title = page_title(html)?;
    let suffix = " - Google Drive";
    if title.len() > suffix.len() && title.to_ascii_lowercase().ends_with(" - google drive") {
        let stem = title[..title.len() - suffix.len()].trim();
        if !stem.is_empty() && !stem.to_ascii_lowercase().contains("google drive") {
            return clean_basename(stem);
        }
    }
    None
}

fn unescape_json_string(raw: &[u8]) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] != b'\\' {
            out.push(raw[i]);
            i += 1;
            continue;
        }
        let Some(&esc) = raw.get(i + 1) else {
            break;
        };
        i += 2;
        match esc {
            b'"' => out.push(b'"'),
            b'\\' => out.push(b'\\'),
            b'/' => out.push(b'/'),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'u' => {
                if i + 4 <= raw.len()
                    && let Ok(hex) = std::str::from_utf8(&raw[i..i + 4])
                    && let Ok(code) = u32::from_str_radix(hex, 16)
                {
                    i += 4;
                    let mut ch = char::from_u32(code);
                    if (0xD800..=0xDBFF).contains(&code)
                        && raw.get(i..i + 2) == Some(b"\\u")
                        && i + 6 <= raw.len()
                        && let Ok(low_hex) = std::str::from_utf8(&raw[i + 2..i + 6])
                        && let Ok(low) = u32::from_str_radix(low_hex, 16)
                        && (0xDC00..=0xDFFF).contains(&low)
                        && let Some(paired) =
                            char::from_u32(0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00))
                    {
                        ch = Some(paired);
                        i += 6;
                    }
                    if let Some(ch) = ch.filter(|c| *c != '\0') {
                        let mut buf = [0u8; 4];
                        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    }
                    continue;
                }
            }
            other => out.push(other),
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

enum DriveStep {
    Next(String),
    Fail(String),
}

fn parse_drive_step(html: &str, page_url: &str) -> DriveStep {
    let bytes = html.as_bytes();

    // 1. The modern confirmation form: <form id="download-form" ...>.
    let mut pos = 0;
    while let Some(open) = find_ci_from(bytes, b"<form", pos) {
        let Some(end) = tag_end(bytes, open + 5) else {
            break;
        };
        pos = end + 1;
        let tag = slice_at(html, open, end + 1);
        let attrs = attrs_of_tag(tag);
        let action = attr(&attrs, "action").unwrap_or_else(|| page_url.to_owned());
        let form_id = attr(&attrs, "id").unwrap_or_default();
        let close = find_ci_from(bytes, b"</form>", end + 1).unwrap_or(bytes.len());

        let mut params: Vec<(String, String)> = Vec::new();
        let mut inner = end + 1;
        while inner < close {
            let Some(input_open) = find_ci_from(bytes, b"<input", inner) else {
                break;
            };
            if input_open >= close {
                break;
            }
            let Some(input_end) = tag_end(bytes, input_open + 6) else {
                break;
            };
            inner = input_end + 1;
            if input_end > close {
                break;
            }
            let input_attrs = attrs_of_tag(slice_at(html, input_open, input_end + 1));
            let input_type = attr(&input_attrs, "type")
                .unwrap_or_else(|| "text".to_owned())
                .to_ascii_lowercase();
            // Only hidden inputs: <input type="submit"> has no name of its
            // own to contribute, and buttons never go in a form GET.
            if input_type != "hidden" {
                continue;
            }
            if let Some(name) = attr(&input_attrs, "name").filter(|n| !n.is_empty()) {
                let value = attr(&input_attrs, "value").unwrap_or_default();
                params.push((name, value));
            }
        }
        let has_confirm = params.iter().any(|(k, _)| k == "confirm");
        let has_id = params.iter().any(|(k, _)| k == "id");
        let has_export = params.iter().any(|(k, _)| k == "export");
        let action_lower = action.to_ascii_lowercase();
        let downloadish = form_id.eq_ignore_ascii_case("download-form")
            || action_lower.contains("download")
            || (has_confirm && (has_id || has_export));
        if !downloadish || params.is_empty() {
            continue;
        }
        if !has_confirm {
            params.push(("confirm".to_owned(), "t".to_owned()));
        }
        if !has_export && !action_lower.contains("export=") {
            params.insert(0, ("export".to_owned(), "download".to_owned()));
        }
        let Ok(abs_action) = join_url(page_url, &action) else {
            continue;
        };
        let mut merged: Vec<(String, String)> = url_info(&abs_action)
            .map(|info| info.query_pairs)
            .unwrap_or_default();
        for (key, value) in params {
            if let Some(slot) = merged.iter_mut().find(|(held, _)| *held == key) {
                slot.1 = value;
            } else {
                merged.push((key, value));
            }
        }
        let base = abs_action.split(['?', '#']).next().unwrap_or(&abs_action);
        let query = merged
            .iter()
            .map(|(k, v)| format!("{}={}", encode_component(k), encode_component(v)))
            .collect::<Vec<_>>()
            .join("&");
        let next_url = if query.is_empty() {
            base.to_owned()
        } else {
            format!("{base}?{query}")
        };
        if url_info(&next_url).is_ok() {
            return DriveStep::Next(next_url);
        }
    }

    // 2. Older confirmation pages link directly to /uc?export=download&confirm=...
    for strict in [true, false] {
        let mut pos = 0;
        while let Some(open) = find_ci_from(bytes, b"<a", pos) {
            let Some(end) = tag_end(bytes, open + 2) else {
                break;
            };
            pos = end + 1;
            let attrs = attrs_of_tag(slice_at(html, open, end + 1));
            let Some(href) = attr(&attrs, "href") else {
                continue;
            };
            let lower = href.to_ascii_lowercase();
            let matches = if strict {
                lower.contains("confirm=") && lower.contains("download")
            } else {
                lower.contains("export=download")
            };
            if !matches {
                continue;
            }
            let Ok(next_url) = join_url(page_url, &href) else {
                continue;
            };
            if url_info(&next_url).is_ok() {
                return DriveStep::Next(next_url);
            }
        }
    }

    // 3. Embedded viewer data sometimes carries "downloadUrl":"...\u0026...".
    if let Some(key_pos) = find_ci_from(bytes, b"\"downloadurl\"", 0) {
        let mut i = key_pos + b"\"downloadurl\"".len();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b':' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'"' {
                i += 1;
                let start = i;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == b'"' {
                        break;
                    }
                    i += 1;
                }
                if i <= bytes.len() {
                    let decoded = unescape_json_string(bytes_slice(bytes, start, i));
                    if let Ok(next_url) = join_url(page_url, &decoded)
                        && url_info(&next_url).is_ok()
                    {
                        return DriveStep::Next(next_url);
                    }
                }
            }
        }
    }

    DriveStep::Fail(
        "Google Drive returned a web page with no download button: the file may be private, in a folder link, or blocked. Check that it is shared as 'Anyone with the link'"
            .to_owned(),
    )
}

fn element_after_marker(html: &str, marker: &str) -> Option<String> {
    let start = find_ci_from(html.as_bytes(), marker.as_bytes(), 0)?;
    let gt = tag_end(html.as_bytes(), start)?;
    let rest = slice_at(html, gt + 1, (gt + 900).min(html.len()));
    let end = find_ci_from(rest.as_bytes(), b"<", 0).unwrap_or(rest.len());
    let text = unescape_html(&strip_tags(slice_at(rest, 0, end)));
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn drive_page_error(html: &str, page_url: &str) -> Option<String> {
    let host_signin = url_info(page_url)
        .map(|info| is_signin_host(&info.host))
        .unwrap_or(false);
    let lower = html.to_ascii_lowercase();
    if host_signin
        || lower.contains("<title>sign in")
        || (lower.contains("accounts.google.com") && lower.contains("signin"))
    {
        return Some(SIGN_IN_MESSAGE.to_owned());
    }
    let quota = lower.contains("too many users have viewed or downloaded this file recently")
        || lower.contains("download quota for this file")
        || lower.contains("quota exceeded")
        || lower.contains("quota has been exceeded");
    if quota {
        let detail = element_after_marker(html, "uc-error-subcaption")
            .or_else(|| element_after_marker(html, "uc-error-caption"))
            .unwrap_or_else(|| {
                "Too many users have viewed or downloaded this file recently".to_owned()
            });
        return Some(format!(
            "Google Drive's download quota for this file is exceeded ({detail}). Try again later, or copy the file to your own Google Drive and share that copy."
        ));
    }
    if let Some(caption) = element_after_marker(html, "uc-error-caption") {
        return Some(format!("Google Drive could not serve this file: {caption}"));
    }
    None
}

#[derive(Clone, Copy, Debug)]
struct ContentSpan {
    start: u64,
    end: u64,
    total: Option<u64>,
}

fn parse_content_range(header: &str) -> Option<ContentSpan> {
    let trimmed = header.trim();
    if trimmed.len() < 7
        || !trimmed
            .get(..6)
            .is_some_and(|p| p.eq_ignore_ascii_case("bytes "))
    {
        return None;
    }
    let rest = &trimmed[6..];
    let (range, total) = rest.split_once('/')?;
    let (start, end) = range.trim().split_once('-')?;
    let start = start.trim().parse::<u64>().ok()?;
    let end = end.trim().parse::<u64>().ok()?;
    if end < start {
        return None;
    }
    let total = match total.trim() {
        "*" => None,
        other => other.parse::<u64>().ok(),
    };
    Some(ContentSpan { start, end, total })
}

fn total_from_416(header: &str) -> Option<u64> {
    let rest = header.trim();
    if !rest
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("bytes */"))
    {
        return None;
    }
    rest[8..].trim().parse::<u64>().ok()
}

#[derive(Debug)]
enum Stop {
    Cancelled,
    Permanent(String),
    Retry {
        message: String,
        retryable: bool,
        reset_partial: bool,
        retry_after: Option<Duration>,
    },
}

impl Stop {
    fn permanent(message: String) -> Self {
        Self::Permanent(message)
    }

    fn transient(message: String, reset_partial: bool) -> Self {
        Self::Retry {
            message,
            retryable: true,
            reset_partial,
            retry_after: None,
        }
    }

    fn from_http(error: HttpError) -> Self {
        Self::Retry {
            message: error.message,
            retryable: error.retryable,
            reset_partial: false,
            retry_after: None,
        }
    }
}

enum StreamError {
    Cancelled,
    Read(String),
    Write(String),
}

fn part_len(path: &Path) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// Streams one response body into `.part` starting at `write_offset`.
///
/// Returns exact bytes kept from this body on a clean read. On error or
/// panic inside ureq's reader, returns why; whatever was already written
/// to disk stays on disk for a later `Range` resume. File length is set
/// to `write_offset` before writing, so a start over from zero never
/// leaves an old tail behind.
#[allow(clippy::too_many_arguments)]
fn stream_body(
    part_path: &Path,
    write_offset: u64,
    expected: Option<u64>,
    reader: &mut BufReader<Box<dyn Read + Send + Sync>>,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<u64, StreamError> {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(part_path)
            .map_err(|e| StreamError::Write(e.to_string()))?;
        file.seek(SeekFrom::Start(write_offset))
            .map_err(|e| StreamError::Write(e.to_string()))?;
        file.set_len(write_offset)
            .map_err(|e| StreamError::Write(e.to_string()))?;
        let mut buffer = vec![0u8; BUFFER_BYTES];
        let mut read_so_far = 0u64;
        let mut reported = 0u64;
        progress(write_offset, expected.unwrap_or(0));
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(StreamError::Cancelled);
            }
            let read = reader
                .read(&mut buffer)
                .map_err(|e| StreamError::Read(e.to_string()))?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])
                .map_err(|e| StreamError::Write(e.to_string()))?;
            read_so_far += read as u64;
            if read_so_far - reported >= REPORT_EVERY {
                reported = read_so_far;
                progress(write_offset + read_so_far, expected.unwrap_or(0));
            }
            if expected.is_some_and(|exp| read_so_far >= exp) {
                break;
            }
        }
        let kept = expected.map_or(read_so_far, |exp| exp.min(read_so_far));
        file.set_len(write_offset + kept)
            .map_err(|e| StreamError::Write(e.to_string()))?;
        file.flush()
            .map_err(|e| StreamError::Write(e.to_string()))?;
        drop(file);
        Ok(kept)
    }));
    match outcome {
        Ok(result) => result,
        Err(_) => Err(StreamError::Read(
            "response stream ended before its announced length".to_owned(),
        )),
    }
}

/// Downloads `url` into `staging_dir` at original quality, verifies it
/// with `verify`, and returns the staged verified file and its original
/// filename.
///
/// `key` identifies the source in the caller's library (part of the
/// staging file names, alongside a hash of `url`). Partial bytes survive
/// cancellation and process restarts and are resumed with `Range`.
/// `progress` is called with `(bytes_received, total_expected_or_0)`.
/// `http` must not follow redirects on its own (see [`HttpGet`]).
pub fn fetch(
    url: &str,
    staging_dir: &Path,
    key: &str,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
    http: &HttpGet<'_>,
    verify: &VerifyFn<'_>,
) -> Result<Fetched, FetchFailure> {
    let trimmed = url.trim();
    validate_source_url(trimmed).map_err(FetchFailure::Failed)?;
    let drive = drive_target(trimmed).map_err(FetchFailure::Failed)?;
    let (start_url, referer) = match &drive {
        Some(target) => (
            target.canonical_url(),
            Some("https://drive.google.com/".to_owned()),
        ),
        None => (trimmed.to_owned(), None),
    };
    fetch_for(
        trimmed,
        drive,
        start_url,
        referer,
        staging_dir,
        key,
        cancel,
        progress,
        http,
        verify,
    )
}

struct StagePaths {
    part: PathBuf,
    meta: PathBuf,
    verified: PathBuf,
    verified_meta: PathBuf,
}

#[allow(clippy::too_many_arguments)]
fn fetch_for(
    url: &str,
    drive: Option<DriveTarget>,
    start_url: String,
    start_referer: Option<String>,
    staging_dir: &Path,
    key: &str,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
    http: &HttpGet<'_>,
    verify: &VerifyFn<'_>,
) -> Result<Fetched, FetchFailure> {
    std::fs::create_dir_all(staging_dir).map_err(|error| {
        FetchFailure::Failed(format!(
            "could not make staging folder {}: {error}",
            staging_dir.display()
        ))
    })?;
    let tag = staging_key(key, url);
    let paths = StagePaths {
        part: staging_dir.join(format!("{tag}.part")),
        meta: staging_dir.join(format!("{tag}.json")),
        verified: staging_dir.join(format!("{tag}.verified")),
        verified_meta: staging_dir.join(format!("{tag}.verified.json")),
    };

    // A verified download from an earlier press is still sitting here:
    // hand it over without touching the network.
    if let Some(mark) = std::fs::read(&paths.verified_meta)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<VerifiedMark>(&bytes).ok())
        .filter(|mark| mark.url == url && mark.bytes > 0)
        && paths.verified.is_file()
        && part_len(&paths.verified) == mark.bytes
    {
        progress(mark.bytes, mark.bytes);
        return Ok(Fetched {
            staged: paths.verified,
            remote_filename: mark.remote_filename,
            final_url: mark.final_url,
            bytes: mark.bytes,
        });
    }

    // A complete `.part` left behind by a crash between finishing and
    // renaming is verified locally and kept, also without network.
    let meta = read_meta(&paths.meta, url);
    let existing = part_len(&paths.part);
    if existing > 0 && meta.total == Some(existing) && verify(&paths.part).is_ok() {
        return finish_verified(
            &paths,
            url,
            meta.remote_filename,
            start_url.clone(),
            progress,
        );
    }

    let mut cookies = CookieJar::default();
    for attempt in 1..=MAX_ATTEMPTS {
        let outcome = attempt_once(
            url,
            drive.as_ref(),
            &start_url,
            start_referer.as_deref(),
            &paths,
            cancel,
            progress,
            http,
            verify,
            &mut cookies,
        );
        match outcome {
            Ok(fetched) => return Ok(fetched),
            Err(Stop::Cancelled) => return Err(FetchFailure::Cancelled),
            Err(Stop::Permanent(message)) => return Err(FetchFailure::Failed(message)),
            Err(Stop::Retry {
                message,
                retryable,
                reset_partial,
                retry_after,
            }) => {
                if reset_partial {
                    reset_partial_file(&paths.part, &paths.meta, url)
                        .map_err(FetchFailure::Failed)?;
                }
                if cancel.load(Ordering::Relaxed) {
                    return Err(FetchFailure::Cancelled);
                }
                if !retryable || attempt == MAX_ATTEMPTS {
                    let message = if retryable {
                        format!("{message} (gave up after {MAX_ATTEMPTS} attempts)")
                    } else {
                        message
                    };
                    return Err(FetchFailure::Failed(message));
                }
                let backoff = retry_after
                    .unwrap_or_else(|| {
                        Duration::from_secs(1u64 << attempt.saturating_sub(1).min(3))
                    })
                    .min(Duration::from_secs(60));
                #[cfg(test)]
                let backoff = if retry_after.is_some() {
                    backoff.min(Duration::from_millis(10))
                } else {
                    Duration::from_millis(20)
                };
                sleep_cancellable(backoff, cancel);
            }
        }
    }
    Err(FetchFailure::Failed(
        "the download could not be completed".to_owned(),
    ))
}

fn sleep_cancellable(duration: Duration, cancel: &AtomicBool) {
    let total_ms = duration.as_millis() as u64;
    let mut slept = 0u64;
    while slept < total_ms {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let step = (total_ms - slept).min(200);
        std::thread::sleep(Duration::from_millis(step));
        slept += step;
    }
}

fn finish_verified(
    paths: &StagePaths,
    url: &str,
    remote_filename: Option<String>,
    final_url: String,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Fetched, FetchFailure> {
    if paths.verified.exists() {
        std::fs::remove_file(&paths.verified).map_err(|error| {
            FetchFailure::Failed(format!("could not replace old staged file: {error}"))
        })?;
    }
    replace_file(&paths.part, &paths.verified).map_err(|error| {
        FetchFailure::Failed(format!("could not stage the verified video: {error}"))
    })?;
    let bytes = part_len(&paths.verified);
    let mark = VerifiedMark {
        url: url.to_owned(),
        bytes,
        remote_filename: remote_filename.clone(),
        final_url: final_url.clone(),
    };
    write_json_atomic(&paths.verified_meta, &mark).map_err(FetchFailure::Failed)?;
    let _ = std::fs::remove_file(&paths.meta);
    progress(bytes, bytes);
    Ok(Fetched {
        staged: paths.verified.clone(),
        remote_filename,
        final_url,
        bytes,
    })
}

fn display_url(url: &str) -> String {
    match url_info(url) {
        Ok(info) => {
            let origin = origin_of(url);
            format!("{origin}{}", info.path)
        }
        Err(_) => url.split(['?', '#']).next().unwrap_or(url).to_owned(),
    }
}

fn to_stop_failure(failure: FetchFailure) -> Stop {
    match failure {
        FetchFailure::Cancelled => Stop::Cancelled,
        FetchFailure::Failed(message) => Stop::Permanent(message),
    }
}

#[allow(clippy::too_many_arguments)]
fn attempt_once(
    url: &str,
    drive: Option<&DriveTarget>,
    start_url: &str,
    start_referer: Option<&str>,
    paths: &StagePaths,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
    http: &HttpGet<'_>,
    verify: &VerifyFn<'_>,
    cookies: &mut CookieJar,
) -> Result<Fetched, Stop> {
    let mut meta = read_meta(&paths.meta, url);
    let mut already = part_len(&paths.part);
    let mut current = start_url.to_owned();
    let mut referer = start_referer.map(str::to_owned);
    let mut remote_filename = meta.remote_filename.clone();
    let mut redirects = 0usize;
    let mut page_hops = 0usize;
    let mut steps = 0usize;

    loop {
        steps += 1;
        if steps > MAX_STEPS_PER_ATTEMPT {
            return Err(Stop::transient(
                "the download kept redirecting or restarting without making progress".to_owned(),
                false,
            ));
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(Stop::Cancelled);
        }

        let mut headers = vec![
            ("User-Agent".to_owned(), CHROME_UA.to_owned()),
            ("Accept-Encoding".to_owned(), "identity".to_owned()),
            ("Accept".to_owned(), "*/*".to_owned()),
        ];
        if let Some(ref_by) = &referer {
            headers.push(("Referer".to_owned(), ref_by.clone()));
        }
        if let Some(cookie) = cookies.header_for(&current) {
            headers.push(("Cookie".to_owned(), cookie));
        }
        if already > 0 {
            headers.push(("Range".to_owned(), format!("bytes={already}-")));
            if let Some(validator) = meta.etag.clone().or_else(|| meta.last_modified.clone()) {
                headers.push(("If-Range".to_owned(), validator));
            }
        }

        let response = http(&current, &headers).map_err(Stop::from_http)?;
        let status = response.status;
        let effective_url = if response.url.is_empty() {
            current.clone()
        } else {
            response.url.clone()
        };
        for cookie in response.all("set-cookie") {
            cookies.store(cookie, &effective_url);
        }
        let ctype = response
            .header("content-type")
            .unwrap_or("")
            .to_ascii_lowercase();
        let location = response.header("location").map(str::to_owned);
        let content_range = response.header("content-range").map(str::to_owned);
        let content_length = response.header("content-length").map(str::to_owned);
        let etag = response.header("etag").map(str::to_owned);
        let last_modified = response.header("last-modified").map(str::to_owned);
        let disposition = response.header("content-disposition").map(str::to_owned);
        let retry_after_hdr = response.header("retry-after").map(str::to_owned);
        let where_url = display_url(&current);

        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            redirects += 1;
            if redirects > MAX_REDIRECTS {
                return Err(Stop::permanent(
                    "too many redirects without reaching the file".to_owned(),
                ));
            }
            let Some(location) = location else {
                return Err(Stop::permanent(format!(
                    "the server redirected from {where_url} without a Location header"
                )));
            };
            let next = join_url(&effective_url, &location).map_err(Stop::permanent)?;
            let next_info = url_info(&next).map_err(Stop::permanent)?;
            let cur_https = url_info(&effective_url)
                .map(|info| info.scheme == "https")
                .unwrap_or(false);
            if cur_https && next_info.scheme == "http" {
                return Err(Stop::permanent(
                    "refused an insecure redirect from HTTPS down to HTTP".to_owned(),
                ));
            }
            if is_signin_host(&next_info.host) {
                let message = if drive.is_some() {
                    SIGN_IN_MESSAGE.to_owned()
                } else {
                    "the download redirected to a sign-in page rather than a file".to_owned()
                };
                return Err(Stop::permanent(message));
            }
            referer = Some(effective_url.clone());
            current = next;
            continue;
        }

        if status == 416 {
            let total = content_range.as_deref().and_then(total_from_416);
            if already > 0 && total == Some(already) {
                // What is already on disk is the whole file: prove it with
                // the decoder, never with a blind 416 success.
                match verify(&paths.part) {
                    Ok(()) => {
                        return finish_verified(
                            paths,
                            url,
                            remote_filename,
                            effective_url.clone(),
                            progress,
                        )
                        .map_err(to_stop_failure);
                    }
                    Err(why) => {
                        reset_partial_file(&paths.part, &paths.meta, url)
                            .map_err(Stop::permanent)?;
                        if !why.redownloadable {
                            return Err(Stop::Retry {
                                message: format!(
                                    "the downloaded file is not a video: {}",
                                    why.message
                                ),
                                retryable: false,
                                reset_partial: false,
                                retry_after: None,
                            });
                        }
                        return Err(Stop::transient(
                            format!(
                                "a partial file on disk failed its check ({}) - fetching fresh",
                                why.message
                            ),
                            false,
                        ));
                    }
                }
            }
            // Partial longer than the remote file, or server will not
            // serve this range: start clean from byte zero.
            reset_partial_file(&paths.part, &paths.meta, url).map_err(Stop::permanent)?;
            meta = PartialMeta {
                url: url.to_owned(),
                ..PartialMeta::default()
            };
            already = 0;
            continue;
        }

        if status != 200 && status != 206 {
            if status == 408 || status == 429 || (500..=599).contains(&status) {
                let mut retry_after = retry_after_hdr
                    .as_deref()
                    .and_then(|value| value.trim().parse::<u64>().ok())
                    .map(Duration::from_secs);
                if status == 429 && retry_after.is_none() {
                    retry_after = Some(Duration::from_secs(5));
                }
                return Err(Stop::Retry {
                    message: format!("the server answered HTTP {status} for {where_url}"),
                    retryable: true,
                    reset_partial: false,
                    retry_after,
                });
            }
            if drive.is_some() && ctype.contains("html") {
                let mut reader = BufReader::with_capacity(BUFFER_BYTES, response.body);
                if let Ok(html) = read_html(&mut reader, cancel)
                    && let Some(message) = drive_page_error(&html, &effective_url)
                {
                    return Err(Stop::permanent(message));
                }
            }
            return Err(Stop::permanent(format!(
                "the server answered HTTP {status} for {where_url} - the link may be private, expired or deleted"
            )));
        }

        let mut reader = BufReader::with_capacity(BUFFER_BYTES, response.body);
        let head = peek_head(&mut reader).map_err(|message| Stop::transient(message, false))?;
        let is_html = ctype.contains("text/html")
            || ctype.contains("application/xhtml")
            || looks_like_html(&head);
        if is_html {
            let html = read_html(&mut reader, cancel)?;
            if drive.is_none() {
                let title = page_title(&html).unwrap_or_else(|| "web page".to_owned());
                return Err(Stop::permanent(format!(
                    "the link returned an HTML page ({title}) instead of a video file - use a direct video download link that does not need a browser"
                )));
            }
            if let Some(message) = drive_page_error(&html, &effective_url) {
                return Err(Stop::permanent(message));
            }
            if remote_filename.is_none()
                && let Some(name) = extract_page_filename(&html)
            {
                remote_filename = Some(name);
            }
            match parse_drive_step(&html, &effective_url) {
                DriveStep::Next(next_url) => {
                    let next_info = url_info(&next_url).map_err(Stop::permanent)?;
                    if next_info.scheme == "http"
                        && url_info(&effective_url)
                            .map(|info| info.scheme == "https")
                            .unwrap_or(false)
                    {
                        return Err(Stop::permanent(
                            "Google Drive pointed the download at an insecure HTTP address"
                                .to_owned(),
                        ));
                    }
                    if is_signin_host(&next_info.host) {
                        return Err(Stop::permanent(SIGN_IN_MESSAGE.to_owned()));
                    }
                    page_hops += 1;
                    if page_hops > MAX_PAGE_HOPS {
                        return Err(Stop::permanent(
                            "Google Drive kept showing download pages instead of the file - check the link's sharing settings"
                                .to_owned(),
                        ));
                    }
                    referer = Some(effective_url.clone());
                    current = next_url;
                    continue;
                }
                DriveStep::Fail(message) => return Err(Stop::permanent(message)),
            }
        }

        if ctype.starts_with("text/") || ctype.contains("json") || ctype.contains("xml") {
            return Err(Stop::permanent(format!(
                "the link returned {ctype} rather than a video file"
            )));
        }
        if head.is_empty() || content_length.as_deref() == Some("0") {
            if content_length.as_deref() == Some("0") {
                return Err(Stop::permanent(
                    "the server returned an empty (zero-byte) file".to_owned(),
                ));
            }
            return Err(Stop::transient(
                "the connection closed before sending any file bytes".to_owned(),
                false,
            ));
        }

        if let Some(name) = disposition.as_deref().and_then(filename_from_disposition) {
            remote_filename = Some(name);
        }

        let cr = content_range.as_deref().and_then(parse_content_range);
        let length_header: Option<u64> = content_length
            .as_deref()
            .and_then(|value| value.trim().parse().ok());

        let (write_offset, body_expected, total_expected) = if status == 206 {
            let Some(span) = cr else {
                return Err(Stop::transient(
                    "the server answered 206 without a valid Content-Range".to_owned(),
                    false,
                ));
            };
            if span.start != already {
                reset_partial_file(&paths.part, &paths.meta, url).map_err(Stop::permanent)?;
                meta = PartialMeta {
                    url: url.to_owned(),
                    ..PartialMeta::default()
                };
                already = 0;
                continue;
            }
            if let (Some(old), Some(new)) = (meta.total, span.total)
                && old != new
            {
                reset_partial_file(&paths.part, &paths.meta, url).map_err(Stop::permanent)?;
                meta = PartialMeta {
                    url: url.to_owned(),
                    ..PartialMeta::default()
                };
                already = 0;
                continue;
            }
            let body = span.end - span.start + 1;
            if length_header.is_some_and(|len| len != body) {
                return Err(Stop::transient(
                    "server gave conflicting Content-Length and Content-Range headers".to_owned(),
                    false,
                ));
            }
            (already, Some(body), span.total.or(meta.total))
        } else {
            // 200 to a Range ask means "here is the whole file": start at
            // byte zero and truncate whatever partial we had.
            (0, length_header, length_header.or(meta.total))
        };

        meta.total = total_expected;
        meta.etag = etag.as_deref().and_then(strong_etag);
        meta.last_modified = last_modified.or(meta.last_modified);
        meta.remote_filename = remote_filename.clone();
        write_json_atomic(&paths.meta, &meta).map_err(|message| Stop::Retry {
            message,
            retryable: false,
            reset_partial: false,
            retry_after: None,
        })?;

        return match stream_body(
            &paths.part,
            write_offset,
            body_expected,
            &mut reader,
            cancel,
            progress,
        ) {
            Ok(body_read) => {
                let disk_len = write_offset + body_read;
                let short = match body_expected {
                    Some(expected) if body_read < expected => Some(format!(
                        "response body arrived short ({body_read} of {expected} bytes)"
                    )),
                    _ => None,
                };
                if let Some(message) = short {
                    return Err(Stop::Retry {
                        message,
                        retryable: true,
                        reset_partial: false,
                        retry_after: None,
                    });
                }
                if let Some(total) = total_expected
                    && disk_len != total
                {
                    if disk_len > total {
                        return Err(Stop::transient(
                            format!("received {disk_len} bytes where {total} were expected"),
                            true,
                        ));
                    }
                    return Err(Stop::transient(
                        format!("received {disk_len} of {total} bytes"),
                        false,
                    ));
                }
                match verify(&paths.part) {
                    Ok(()) => finish_verified(
                        paths,
                        url,
                        remote_filename,
                        effective_url.clone(),
                        progress,
                    )
                    .map_err(to_stop_failure),
                    Err(why) => {
                        reset_partial_file(&paths.part, &paths.meta, url)
                            .map_err(Stop::permanent)?;
                        if !why.redownloadable {
                            return Err(Stop::Retry {
                                message: format!(
                                    "the downloaded file is not a video: {}",
                                    why.message
                                ),
                                retryable: false,
                                reset_partial: false,
                                retry_after: None,
                            });
                        }
                        return Err(Stop::transient(
                            format!(
                                "the downloaded bytes failed the video check ({}) - fetching fresh",
                                why.message
                            ),
                            false,
                        ));
                    }
                }
            }
            Err(StreamError::Cancelled) => Err(Stop::Cancelled),
            Err(StreamError::Write(message)) => Err(Stop::Retry {
                message: format!("could not write {}: {message}", paths.part.display()),
                retryable: false,
                reset_partial: false,
                retry_after: None,
            }),
            Err(StreamError::Read(message)) => Err(Stop::transient(message, false)),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("concat-source-fetch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    fn fake_mp4(len: usize) -> Vec<u8> {
        let mut bytes = vec![0u8; len.max(64)];
        let box_size = (bytes.len() as u32).to_be_bytes();
        bytes[0..4].copy_from_slice(&box_size);
        bytes[4..8].copy_from_slice(b"ftyp");
        bytes[8..12].copy_from_slice(b"isom");
        let mut seed: u32 = 0x9e37_79b9;
        for b in bytes.iter_mut().skip(32) {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            *b = (seed & 0xff) as u8;
        }
        bytes
    }

    fn verify_mp4_magic(path: &Path) -> Result<(), VerifyError> {
        let len = part_len(path);
        if len < 64 {
            return Err(VerifyError::corrupt(
                "file too small to be a clip".to_owned(),
            ));
        }
        let mut head = [0u8; 8];
        let read = std::fs::File::open(path)
            .and_then(|mut f| f.read(&mut head))
            .map_err(|e| VerifyError::corrupt(e.to_string()))?;
        if read < 8 || head[4..8] != *b"ftyp" {
            return Err(VerifyError::not_video(
                "not a video container (no ftyp header)".to_owned(),
            ));
        }
        Ok(())
    }

    fn test_agent() -> ureq::Agent {
        ureq::AgentBuilder::new()
            .redirects(0)
            .try_proxy_from_env(false)
            .timeout_connect(Duration::from_secs(5))
            .timeout_read(Duration::from_secs(10))
            .build()
    }

    fn test_http(url: &str, headers: &[(String, String)]) -> Result<HttpResponse, HttpError> {
        let mut req = test_agent().get(url);
        for (name, value) in headers {
            req = req.set(name.as_str(), value.as_str());
        }
        match req.call() {
            Ok(response) => Ok(HttpResponse::from_ureq(response)),
            Err(ureq::Error::Status(_, response)) => Ok(HttpResponse::from_ureq(response)),
            Err(error) => Err(HttpError {
                message: error.to_string(),
                retryable: error.kind() != ureq::ErrorKind::InvalidUrl,
            }),
        }
    }

    struct Reply {
        status: u16,
        reason: &'static str,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
        send_body: bool,
    }

    impl Reply {
        fn ok(body: Vec<u8>, ctype: &str) -> Self {
            Self {
                status: 200,
                reason: "OK",
                headers: vec![("Content-Type".to_owned(), ctype.to_owned())],
                body,
                send_body: true,
            }
        }
    }

    /// Serves exactly `max` connections and then drops its listener, so
    /// any unexpected extra network fetch fails with connection refused.
    fn spawn_server<F>(max: usize, handler: F) -> (String, std::thread::JoinHandle<()>)
    where
        F: Fn(usize, &str) -> Reply + Send + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");
        let origin = format!("http://127.0.0.1:{}", addr.port());
        let handle = std::thread::spawn(move || {
            for index in 0..max {
                let Some(Ok(mut stream)) = listener.incoming().next() else {
                    break;
                };
                stream
                    .set_read_timeout(Some(Duration::from_secs(10)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(10)))
                    .unwrap();
                let mut raw = Vec::new();
                let mut chunk = [0u8; 1024];
                loop {
                    match stream.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(n) => {
                            raw.extend_from_slice(&chunk[..n]);
                            if find_ci_from(&raw, b"\r\n\r\n", 0).is_some() || raw.len() > 32_768 {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                let request = String::from_utf8_lossy(&raw).into_owned();
                let reply = handler(index, &request);
                let mut head = format!(
                    "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n",
                    reply.status,
                    reply.reason,
                    reply.body.len()
                );
                for (k, v) in &reply.headers {
                    if k.eq_ignore_ascii_case("content-length") {
                        continue;
                    }
                    head.push_str(&format!("{k}: {v}\r\n"));
                }
                head.push_str("\r\n");
                let _ = stream.write_all(head.as_bytes());
                if reply.send_body {
                    let _ = stream.write_all(&reply.body);
                }
                let _ = stream.flush();
            }
        });
        (origin, handle)
    }

    fn request_header<'a>(request: &'a str, name: &str) -> Option<&'a str> {
        request.lines().find_map(|line| {
            let (k, v) = line.split_once(':')?;
            k.trim().eq_ignore_ascii_case(name).then(|| v.trim())
        })
    }

    #[test]
    fn urls_are_checked_before_fetching() {
        assert!(validate_source_url("https://example.com/a.mp4").is_ok());
        assert!(
            validate_source_url(
                "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOpQrSt/view?usp=sharing"
            )
            .is_ok()
        );
        assert!(validate_source_url("ftp://example.com/a.mp4").is_err());
        assert!(
            validate_source_url("https://drive.google.com/drive/folders/1AbCdEfGhIjKlMnOpQrSt")
                .is_err()
        );
        assert!(
            validate_source_url("https://docs.google.com/spreadsheets/d/1AbCdEfGhIjKl/edit")
                .is_err()
        );
        assert!(validate_source_url("https://drive.google.com/open").is_err());

        let drive = drive_target(
            "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOpQrSt/view?usp=sharing&resourcekey=0-xyz",
        )
        .unwrap()
        .unwrap();
        assert_eq!(drive.id, "1AbCdEfGhIjKlMnOpQrSt");
        assert_eq!(
            drive.canonical_url(),
            "https://drive.google.com/uc?export=download&id=1AbCdEfGhIjKlMnOpQrSt&resourcekey=0-xyz"
        );
        assert!(
            drive_target("https://example.com/file/d/1AbCdEfGhIjKl/view")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn names_and_staging_keys_are_clean_and_meaningful() {
        assert_eq!(
            extension_of("https://example.com/a/b/clip.MOV?x=1"),
            Some("mov".to_owned())
        );
        assert_eq!(extension_of("https://example.com/uc?export=download"), None);
        assert_eq!(
            file_name(
                "The funniest moment!",
                "a1b2c3d4e5f6",
                "https://example.com/one.mp4"
            ),
            "The-funniest-moment-a1b2c3d4e5f6.mp4"
        );
        assert_eq!(
            target_file_name(
                "Drive 1AbCdE",
                "id1",
                "https://drive.google.com/file/d/1AbCdEfGhIjK/view",
                Some("Big Buck Bunny.mp4"),
                "https://drive.usercontent.google.com/download"
            ),
            "Big-Buck-Bunny-id1.mp4"
        );
        assert_eq!(
            target_file_name(
                "My name",
                "id1",
                "https://example.com/a",
                Some("remote-title.webm"),
                "https://example.com/a"
            ),
            "My-name-id1.webm"
        );
        let drive_url = "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOpQrSt/view";
        assert_eq!(derived_name(drive_url), "Drive 1AbCdE");
        assert!(is_auto_name("view", drive_url));
        assert!(is_auto_name("Drive 1AbCdE", drive_url));
        assert!(!is_auto_name("My explicit clip", drive_url));
        assert_eq!(
            remote_title("Big Buck Bunny.mp4"),
            Some("Big Buck Bunny".to_owned())
        );
        assert_eq!(remote_title("..."), None);

        let k1 = staging_key("abc/id", "https://a.example/x");
        let k2 = staging_key("abc/id", "https://a.example/y");
        assert_ne!(k1, k2, "different URLs never share a partial file");
        assert!(!k1.contains('/') && !k1.contains('.'));
    }

    #[test]
    fn disposition_and_drive_markup_parsers_extract_exact_fields() {
        assert_eq!(
            filename_from_disposition("attachment; filename=\"Big Buck Bunny.mp4\""),
            Some("Big Buck Bunny.mp4".to_owned())
        );
        assert_eq!(
            filename_from_disposition("attachment; filename*=UTF-8''%E4%BD%A0%E5%A5%BD.mp4"),
            Some("你好.mp4".to_owned())
        );
        assert_eq!(
            filename_from_disposition("attachment; filename=\"../../evil.mp4\""),
            Some("evil.mp4".to_owned())
        );

        let html = r#"<html><head><title>Big Buck Bunny.mp4 - Google Drive</title></head>
            <body><form id="download-form" action="https://drive.usercontent.google.com/download" method="get">
            <input type="hidden" name="id" value="abc123xyz99">
            <input type="hidden" name="export" value="download">
            <input type="hidden" name="confirm" value="t">
            <input type="hidden" name="uuid" value="fresh-uuid-42">
            <input type="submit" value="Download anyway">
            </form></body></html>"#;
        assert_eq!(
            extract_page_filename(html),
            Some("Big Buck Bunny.mp4".to_owned())
        );
        match parse_drive_step(
            html,
            "https://drive.google.com/uc?export=download&id=abc123xyz99",
        ) {
            DriveStep::Next(url) => {
                assert!(url.starts_with("https://drive.usercontent.google.com/download?"));
                assert!(url.contains("uuid=fresh-uuid-42"));
                assert!(url.contains("confirm=t"));
                assert!(url.contains("id=abc123xyz99"));
                assert!(
                    !url.contains("submit"),
                    "submit buttons never go in the GET: {url}"
                );
            }
            DriveStep::Fail(m) => panic!("expected a form step: {m}"),
        }

        let legacy = r#"<a id="uc-download-link" href="/uc?export=download&amp;confirm=abcd&amp;id=xyz">Download</a>"#;
        match parse_drive_step(legacy, "https://drive.google.com/uc?export=download&id=xyz") {
            DriveStep::Next(url) => {
                assert_eq!(
                    url,
                    "https://drive.google.com/uc?export=download&confirm=abcd&id=xyz"
                );
            }
            DriveStep::Fail(m) => panic!("expected legacy link: {m}"),
        }

        let json_plain = r#"<script>{"downloadUrl":"https://drive.usercontent.google.com/download?id=abc\u0026export=download\u0026confirm=t"}</script>"#;
        match parse_drive_step(json_plain, "https://drive.google.com/") {
            DriveStep::Next(url) => {
                assert_eq!(
                    url,
                    "https://drive.usercontent.google.com/download?id=abc&export=download&confirm=t"
                );
            }
            DriveStep::Fail(m) => panic!("expected json downloadUrl: {m}"),
        }

        let quota = r#"<html><head><title>Google Drive - Quota exceeded</title></head><body><div class="uc-error-caption">Sorry, you can't view or download this file at this time.</div><p class="uc-error-subcaption">Too many users have viewed or downloaded this file recently. Please try accessing the file again later.</p></body></html>"#;
        let err = drive_page_error(quota, "https://drive.google.com/uc").expect("quota error");
        assert!(err.contains("quota") && err.contains("Too many users"));
        assert!(drive_page_error(html, "https://drive.google.com/uc").is_none());

        assert!(looks_like_html(
            b"  \n<!-- comment --><!DOCTYPE html><html>"
        ));
        assert!(!looks_like_html(
            b"\x00\x00\x00\x20ftypisom\x00\x00\x00\x00"
        ));
    }

    #[test]
    fn cookie_jar_scopes_domain_path_and_secure() {
        let mut jar = CookieJar::default();
        jar.store(
            "NID=secret; Domain=.google.com; Path=/",
            "https://drive.google.com/uc",
        );
        jar.store("SID=hostonly; Path=/", "https://drive.google.com/");
        jar.store("CONF=xyz; Path=/download", "https://drive.google.com/uc");
        jar.store(
            "SECURE=s; Secure; Domain=.google.com",
            "https://drive.google.com/",
        );

        let h = jar
            .header_for("https://drive.usercontent.google.com/download")
            .unwrap_or_default();
        assert!(h.contains("NID=secret"));
        assert!(
            !h.contains("SID=hostonly"),
            "host-only cookie stays on its host"
        );
        assert!(
            !h.contains("CONF=xyz"),
            "host-only cookie not sent to usercontent host"
        );
        assert!(
            jar.header_for("https://drive.google.com/download")
                .unwrap_or_default()
                .contains("CONF=xyz")
        );

        let other_path = jar
            .header_for("https://drive.google.com/download/other")
            .unwrap_or_default();
        assert!(
            other_path.contains("CONF=xyz"),
            "Path=/download matches below"
        );
        let bad_boundary = jar
            .header_for("https://drive.google.com/downloaded")
            .unwrap_or_default();
        assert!(
            !bad_boundary.contains("CONF=xyz"),
            "/download does not match /downloaded"
        );

        let insecure = jar
            .header_for("http://drive.google.com/download")
            .unwrap_or_default();
        assert!(
            !insecure.contains("SECURE=s"),
            "Secure cookie never over plain HTTP"
        );

        jar.store("EVIL=1; Domain=evil.com", "https://drive.google.com/");
        assert!(
            !jar.header_for("https://evil.com/")
                .unwrap_or_default()
                .contains("EVIL=1")
        );
        assert!(
            !jar.header_for("https://notgoogle.com/")
                .unwrap_or_default()
                .contains("NID")
        );
    }

    #[test]
    fn ureq_into_reader_never_panics_on_a_short_small_body() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let handle = std::thread::spawn(move || {
            if let Some(Ok(mut s)) = listener.incoming().next() {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf);
                let _ = s.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 5000\r\nConnection: close\r\n\r\n<html>short",
                );
                let _ = s.flush();
            }
        });
        let raw_resp = test_agent()
            .get(&format!("http://127.0.0.1:{port}/"))
            .call()
            .unwrap();
        let mut wrapped = HttpResponse::from_ureq(raw_resp);
        let mut out = Vec::new();
        let result = wrapped.body.read_to_end(&mut out);
        assert!(
            result.is_err() || out.len() < 5000,
            "never invents bytes or panics"
        );
        handle.join().unwrap();
    }

    #[test]
    fn non_drive_html_and_json_are_never_written_to_part() {
        let (origin, server) = spawn_server(1, |_, _| {
            Reply::ok(
                b"<html><head><title>Sign in to my site</title></head><body>login</body></html>"
                    .to_vec(),
                "text/html; charset=utf-8",
            )
        });
        let dir = scratch("html-reject");
        let url = format!("{origin}/clip.mp4");
        let result = fetch(
            &url,
            &dir,
            "src1",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        );
        match result {
            Err(FetchFailure::Failed(msg)) => assert!(msg.contains("HTML page"), "{msg}"),
            other => panic!("HTML page must fail: {other:?}"),
        }
        let tag = staging_key("src1", &url);
        assert_eq!(part_len(&dir.join(format!("{tag}.part"))), 0);
        server.join().unwrap();

        let (origin2, server2) = spawn_server(1, |_, _| {
            Reply::ok(b"{\"error\":\"quota\"}".to_vec(), "application/json")
        });
        let url2 = format!("{origin2}/clip.mp4");
        let result = fetch(
            &url2,
            &dir,
            "src2",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        );
        assert!(matches!(result, Err(FetchFailure::Failed(m)) if m.contains("application/json")));
        server2.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_drive_redirects_follow_with_cookies_and_original_bytes() {
        let body = fake_mp4(400_000);
        let expected = body.clone();
        let (origin, server) = spawn_server(3, move |index, request| {
            if index == 0 {
                assert!(request.starts_with("GET /start"));
                Reply {
                    status: 302,
                    reason: "Found",
                    headers: vec![
                        ("Location".to_owned(), "/hop".to_owned()),
                        ("Set-Cookie".to_owned(), "token=abc123; Path=/".to_owned()),
                    ],
                    body: Vec::new(),
                    send_body: false,
                }
            } else if index == 1 {
                assert!(
                    request_header(request, "Cookie").is_some_and(|c| c.contains("token=abc123"))
                );
                Reply {
                    status: 302,
                    reason: "Found",
                    headers: vec![("Location".to_owned(), "/files/final.mp4".to_owned())],
                    body: Vec::new(),
                    send_body: false,
                }
            } else {
                assert!(request.starts_with("GET /files/final.mp4"));
                assert_eq!(request_header(request, "Accept-Encoding"), Some("identity"));
                Reply::ok(expected.clone(), "video/mp4")
            }
        });
        let dir = scratch("redirect");
        let fetched = fetch(
            &format!("{origin}/start"),
            &dir,
            "clip",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        )
        .expect("redirect chain reaches original bytes");
        assert_eq!(std::fs::read(&fetched.staged).unwrap(), body);
        assert_eq!(fetched.bytes, body.len() as u64);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drive_form_flow_downloads_original_bytes_and_caches_without_network() {
        let body = fake_mp4(3 * 1024 * 1024 + 777);
        let expected2 = body.clone();
        let drive = DriveTarget {
            id: "0ByeS4oOUV49Zzh4".to_owned(),
            resource_key: None,
        };
        let drive_id = drive.id.clone();
        let (origin, server) = spawn_server(3, move |index, request| match index {
            0 => {
                assert!(request.starts_with("GET /uc?"));
                Reply {
                    status: 302,
                    reason: "Found",
                    headers: vec![
                        ("Location".to_owned(), "/confirm-page?id=page".to_owned()),
                        (
                            "Set-Cookie".to_owned(),
                            "drive_session=ok123; Path=/".to_owned(),
                        ),
                    ],
                    body: Vec::new(),
                    send_body: false,
                }
            }
            1 => {
                assert!(request.starts_with("GET /confirm-page"));
                assert!(
                    request_header(request, "Cookie")
                        .is_some_and(|c| c.contains("drive_session=ok123"))
                );
                let page = format!(
                    "<html><head><title>Big Buck Bunny.mp4 - Google Drive</title></head><body><form id=\"download-form\" action=\"/download-file\" method=\"get\"><input type=\"hidden\" name=\"id\" value=\"{drive_id}\"><input type=\"hidden\" name=\"export\" value=\"download\"><input type=\"hidden\" name=\"confirm\" value=\"t\"><input type=\"hidden\" name=\"uuid\" value=\"uuid-fresh-999\"><input type=\"submit\" value=\"Download\"></form></body></html>"
                );
                Reply::ok(page.into_bytes(), "text/html; charset=utf-8")
            }
            2 => {
                assert!(request.starts_with("GET /download-file?"));
                assert!(request.contains("uuid=uuid-fresh-999"));
                assert!(request.contains("confirm=t"));
                assert!(!request.contains("submit"));
                assert!(
                    request_header(request, "Referer").is_some_and(|r| r.contains("/confirm-page"))
                );
                Reply {
                    status: 200,
                    reason: "OK",
                    headers: vec![
                        ("Content-Type".to_owned(), "video/mp4".to_owned()),
                        (
                            "Content-Disposition".to_owned(),
                            "attachment; filename=\"Big Buck Bunny.mp4\"".to_owned(),
                        ),
                    ],
                    body: expected2.clone(),
                    send_body: true,
                }
            }
            _ => unreachable!(),
        });
        let dir = scratch("drive-flow");
        let key = "drive-key";
        let source_url = "https://drive.google.com/file/d/0ByeS4oOUV49Zzh4/view";
        let start = format!("{origin}/uc?export=download&id={}", drive.id);
        let fetched = fetch_for(
            source_url,
            Some(drive.clone()),
            start.clone(),
            Some(format!("{origin}/")),
            &dir,
            key,
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        )
        .expect("drive form flow succeeds");
        assert_eq!(fetched.bytes, body.len() as u64);
        assert_eq!(
            fetched.remote_filename.as_deref(),
            Some("Big Buck Bunny.mp4")
        );
        assert_eq!(std::fs::read(&fetched.staged).unwrap(), body);
        server.join().unwrap();

        // Second fetch answers from the verified receipt: listener is gone.
        let again = fetch_for(
            source_url,
            Some(drive),
            start,
            None,
            &dir,
            key,
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        )
        .expect("cached verified copy");
        assert_eq!(again.staged, fetched.staged);
        assert_eq!(std::fs::read(&again.staged).unwrap(), body);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drive_quota_and_signin_fail_immediately() {
        let quota_html = b"<html><head><title>Google Drive - Quota exceeded</title></head><body><div class=\"uc-error-caption\">Sorry</div><p class=\"uc-error-subcaption\">Too many users have viewed or downloaded this file recently.</p></body></html>".to_vec();
        let (origin, server) =
            spawn_server(1, move |_, _| Reply::ok(quota_html.clone(), "text/html"));
        let drive = DriveTarget {
            id: "quotafile1234".to_owned(),
            resource_key: None,
        };
        let dir = scratch("quota");
        let start = format!("{origin}/uc?export=download&id=quotafile1234");
        let source_url = "https://drive.google.com/file/d/quotafile1234/view";
        let result = fetch_for(
            source_url,
            Some(drive),
            start,
            None,
            &dir,
            "q",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        );
        assert!(matches!(result, Err(FetchFailure::Failed(m)) if m.contains("quota")));
        server.join().unwrap();
        let tag = staging_key("q", source_url);
        assert_eq!(part_len(&dir.join(format!("{tag}.part"))), 0);

        let (origin2, server2) = spawn_server(1, |_, _| Reply {
            status: 302,
            reason: "Found",
            headers: vec![(
                "Location".to_owned(),
                "https://accounts.google.com/v3/signin/identifier".to_owned(),
            )],
            body: Vec::new(),
            send_body: false,
        });
        let drive2 = DriveTarget {
            id: "privatefile123".to_owned(),
            resource_key: None,
        };
        let start2 = format!("{origin2}/uc?export=download&id=privatefile123");
        let result = fetch_for(
            "https://drive.google.com/file/d/privatefile123/view",
            Some(drive2),
            start2,
            None,
            &dir,
            "p",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        );
        assert!(
            matches!(result, Err(FetchFailure::Failed(m)) if m.contains("Anyone with the link"))
        );
        server2.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn short_body_is_resumed_in_the_same_call_from_partial_offset() {
        let body = fake_mp4(120_000);
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let expected_body = body.clone();
        let handle = std::thread::spawn(move || {
            let mut s = listener.incoming().next().unwrap().unwrap();
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                expected_body.len()
            );
            let _ = s.write_all(&expected_body[..30_000]);
            let _ = s.flush();
            drop(s);

            let mut s2 = listener.incoming().next().unwrap().unwrap();
            let mut buf2 = [0u8; 4096];
            let n = s2.read(&mut buf2).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf2[..n]).into_owned();
            assert_eq!(request_header(&req, "Range"), Some("bytes=30000-"));
            let rest = &expected_body[30_000..];
            let _ = write!(
                s2,
                "HTTP/1.1 206 Partial Content\r\nContent-Type: video/mp4\r\nContent-Range: bytes 30000-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                expected_body.len() - 1,
                expected_body.len(),
                rest.len()
            );
            let _ = s2.write_all(rest);
            let _ = s2.flush();
        });

        let dir = scratch("short-body");
        let url = format!("http://127.0.0.1:{port}/clip.mp4");
        let fetched = fetch(
            &url,
            &dir,
            "short",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        )
        .expect("internal retry resumes the short body");
        handle.join().unwrap();
        assert_eq!(std::fs::read(&fetched.staged).unwrap(), body);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancelled_download_resumes_on_next_press() {
        let body = fake_mp4(900_000);
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let expected_body = body.clone();
        let handle = std::thread::spawn(move || {
            let mut s = listener.incoming().next().unwrap().unwrap();
            s.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nETag: \"v1\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                expected_body.len()
            );
            let _ = s.write_all(&expected_body[..200_000]);
            let _ = s.flush();
            std::thread::sleep(Duration::from_millis(500));
            for chunk in expected_body[200_000..].chunks(8192) {
                if s.write_all(chunk).is_err() {
                    break;
                }
            }
            drop(s);

            let mut s2 = listener.incoming().next().unwrap().unwrap();
            s2.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
            let mut buf2 = [0u8; 4096];
            let n = s2.read(&mut buf2).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf2[..n]).into_owned();
            let range = request_header(&req, "Range").expect("Range sent on resume");
            let from: usize = range
                .trim_start_matches("bytes=")
                .trim_end_matches('-')
                .parse()
                .unwrap();
            assert!(
                from > 0 && from < expected_body.len(),
                "partial offset {from}"
            );
            assert_eq!(request_header(&req, "If-Range"), Some("\"v1\""));
            let rest = &expected_body[from..];
            let _ = write!(
                s2,
                "HTTP/1.1 206 Partial Content\r\nContent-Type: video/mp4\r\nContent-Range: bytes {}-{}/{}\r\nETag: \"v1\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                from,
                expected_body.len() - 1,
                expected_body.len(),
                rest.len()
            );
            let _ = s2.write_all(rest);
            let _ = s2.flush();
        });

        let dir = scratch("cancel-resume");
        let url = format!("http://127.0.0.1:{port}/clip.mp4");
        let cancel = Arc::new(AtomicBool::new(false));
        let stopper = {
            let c = Arc::clone(&cancel);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(150));
                c.store(true, Ordering::Relaxed);
            })
        };
        let first = fetch(
            &url,
            &dir,
            "c",
            &cancel,
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        );
        stopper.join().unwrap();
        assert_eq!(first, Err(FetchFailure::Cancelled));
        let tag = staging_key("c", &url);
        let partial_size = part_len(&dir.join(format!("{tag}.part")));
        assert!(
            partial_size > 0 && partial_size < body.len() as u64,
            "partial size {partial_size}"
        );

        let resumed = fetch(
            &url,
            &dir,
            "c",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &test_http,
            &verify_mp4_magic,
        )
        .expect("resume completes");
        handle.join().unwrap();
        assert_eq!(std::fs::read(&resumed.staged).unwrap(), body);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn status_200_to_range_truncates_and_status_416_checks_total() {
        let body = fake_mp4(80_000);
        let stale = vec![0xAAu8; 300_000];
        let dir = scratch("truncate-200");
        let url = format!("http://127.0.0.1:9/trunc-{}.mp4", std::process::id());
        let tag = staging_key("t200", &url);
        std::fs::write(dir.join(format!("{tag}.part")), &stale).unwrap();
        write_json_atomic(
            &dir.join(format!("{tag}.json")),
            &PartialMeta {
                url: url.clone(),
                total: Some(stale.len() as u64),
                ..PartialMeta::default()
            },
        )
        .unwrap();
        let expected = body.clone();
        let http_url = url.clone();
        let http = move |_u: &str, headers: &[(String, String)]| {
            assert!(
                headers
                    .iter()
                    .any(|(k, v)| k == "Range" && v.starts_with("bytes="))
            );
            let body = expected.clone();
            Ok(HttpResponse {
                status: 200,
                url: http_url.clone(),
                headers: vec![
                    ("content-type".to_owned(), "video/mp4".to_owned()),
                    ("content-length".to_owned(), body.len().to_string()),
                ],
                body: Box::new(std::io::Cursor::new(body)),
            })
        };
        let fetched = fetch(
            &url,
            &dir,
            "t200",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &http,
            &verify_mp4_magic,
        )
        .expect("200 over partial overwrites cleanly");
        assert_eq!(std::fs::read(&fetched.staged).unwrap(), body);

        let dir2 = scratch("416");
        let url2 = "http://127.0.0.1:9/partial.mp4".to_owned();
        let tag2 = staging_key("t416", &url2);
        std::fs::write(dir2.join(format!("{tag2}.part")), &body).unwrap();
        write_json_atomic(
            &dir2.join(format!("{tag2}.json")),
            &PartialMeta {
                url: url2.clone(),
                total: Some(body.len() as u64),
                ..PartialMeta::default()
            },
        )
        .unwrap();
        let never_http = |_u: &str, _h: &[(String, String)]| -> Result<HttpResponse, HttpError> {
            panic!("no network request allowed for a complete partial with known total");
        };
        let done = fetch(
            &url2,
            &dir2,
            "t416",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &never_http,
            &verify_mp4_magic,
        )
        .expect("complete partial verified without network");
        assert_eq!(std::fs::read(&done.staged).unwrap(), body);

        let dir3 = scratch("416-wire");
        std::fs::write(dir3.join(format!("{tag2}.part")), &body).unwrap();
        write_json_atomic(
            &dir3.join(format!("{tag2}.json")),
            &PartialMeta {
                url: url2.clone(),
                total: None,
                ..PartialMeta::default()
            },
        )
        .unwrap();
        let len = body.len();
        let url_for_416 = url2.clone();
        let http416 = move |_u: &str, _h: &[(String, String)]| {
            Ok(HttpResponse {
                status: 416,
                url: url_for_416.clone(),
                headers: vec![("content-range".to_owned(), format!("bytes */{len}"))],
                body: Box::new(std::io::Cursor::new(Vec::<u8>::new())),
            })
        };
        let done416 = fetch(
            &url2,
            &dir3,
            "t416",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &http416,
            &verify_mp4_magic,
        )
        .expect("416 with matching Content-Range total finishes");
        assert_eq!(std::fs::read(&done416.staged).unwrap(), body);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&dir2);
        let _ = std::fs::remove_dir_all(&dir3);
    }

    #[test]
    fn verify_failures_abort_or_redownload_by_kind() {
        let body = fake_mp4(50_000);
        let dir = scratch("verify-kind");
        let url = "http://test.local/clip.mp4".to_owned();

        let calls = Arc::new(AtomicUsize::new(0));
        let http_calls = Arc::clone(&calls);
        let expected = body.clone();
        let http_url = url.clone();
        let http = move |_u: &str, _h: &[(String, String)]| {
            http_calls.fetch_add(1, Ordering::SeqCst);
            let b = expected.clone();
            Ok(HttpResponse {
                status: 200,
                url: http_url.clone(),
                headers: vec![("content-length".to_owned(), b.len().to_string())],
                body: Box::new(std::io::Cursor::new(b)),
            })
        };
        let not_video = |_p: &Path| {
            Err(VerifyError::not_video(
                "it is a picture, not a video".to_owned(),
            ))
        };
        let r = fetch(
            &url,
            &dir,
            "nv",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &http,
            &not_video,
        );
        assert!(matches!(r, Err(FetchFailure::Failed(m)) if m.contains("picture")));
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "non-video is never downloaded twice"
        );
        let tag = staging_key("nv", &url);
        assert!(!dir.join(format!("{tag}.part")).exists());

        let calls2 = Arc::new(AtomicUsize::new(0));
        let http_calls2 = Arc::clone(&calls2);
        let expected2 = body.clone();
        let url_for_http = url.clone();
        let http2 = move |_u: &str, headers: &[(String, String)]| {
            let n = http_calls2.fetch_add(1, Ordering::SeqCst);
            if n == 1 {
                assert!(
                    headers.iter().all(|(k, _)| k != "Range"),
                    "fresh fetch after corrupt verify"
                );
            }
            let b = expected2.clone();
            Ok(HttpResponse {
                status: 200,
                url: url_for_http.clone(),
                headers: vec![("content-length".to_owned(), b.len().to_string())],
                body: Box::new(std::io::Cursor::new(b)),
            })
        };
        let verify_calls = Arc::new(AtomicUsize::new(0));
        let vc = Arc::clone(&verify_calls);
        let corrupt_once = move |_p: &Path| {
            if vc.fetch_add(1, Ordering::SeqCst) == 0 {
                Err(VerifyError::corrupt("moov atom missing".to_owned()))
            } else {
                Ok(())
            }
        };
        let r2 = fetch(
            &url,
            &dir,
            "c",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &http2,
            &corrupt_once,
        )
        .expect("corrupt download refetched from byte zero and passes");
        assert_eq!(calls2.load(Ordering::SeqCst), 2);
        assert_eq!(std::fs::read(r2.staged).unwrap(), body);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn https_to_http_downgrade_is_refused_without_following() {
        let dir = scratch("downgrade");
        let http = |u: &str, _h: &[(String, String)]| -> Result<HttpResponse, HttpError> {
            if u.starts_with("https://") {
                Ok(HttpResponse {
                    status: 302,
                    url: u.to_owned(),
                    headers: vec![(
                        "location".to_owned(),
                        "http://example.com/steal.mp4".to_owned(),
                    )],
                    body: Box::new(std::io::Cursor::new(Vec::<u8>::new())),
                })
            } else {
                panic!("plain HTTP downgrade URL must never be requested");
            }
        };
        let result = fetch(
            "https://example.com/start.mp4",
            &dir,
            "d",
            &AtomicBool::new(false),
            &mut |_, _| {},
            &http,
            &verify_mp4_magic,
        );
        assert!(matches!(result, Err(FetchFailure::Failed(m)) if m.contains("HTTP")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
