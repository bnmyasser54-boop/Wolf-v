// Rustamic (Dynamic Rust) — Ctrl+Space search bar
// Copyright (C) 2026 AndrewNg (AndrewQng) <https://github.com/AndrewQng/DynamicRust>
// SPDX-License-Identifier: GPL-3.0-only

//! The capsule search bar: builds the URL for a typed query (search engine or a keyword
//! shortcut such as `yt cute cat`) and fetches the site icon shown on the left of the pill.

use crate::config::SearchShortcut;

/// Where the typed text goes in a URL template.
pub const QUERY_PLACEHOLDER: &str = "{q}";

/// (id, display name, URL template, icon host)
pub const ENGINES: [(&str, &str, &str, &str); 5] = [
    (
        "google",
        "Google",
        "https://www.google.com/search?q={q}",
        "google.com",
    ),
    (
        "bing",
        "Bing",
        "https://www.bing.com/search?q={q}",
        "bing.com",
    ),
    (
        "duckduckgo",
        "DuckDuckGo",
        "https://duckduckgo.com/?q={q}",
        "duckduckgo.com",
    ),
    (
        "brave",
        "Brave",
        "https://search.brave.com/search?q={q}",
        "search.brave.com",
    ),
    (
        "yandex",
        "Yandex",
        "https://yandex.com/search/?text={q}",
        "yandex.com",
    ),
];

/// `(name, url template, icon host)` for an engine id; unknown ids fall back to Google.
pub fn engine(id: &str) -> (&'static str, &'static str, &'static str) {
    let found = ENGINES
        .iter()
        .find(|e| e.0.eq_ignore_ascii_case(id.trim()))
        .unwrap_or(&ENGINES[0]);
    (found.1, found.2, found.3)
}

/// Host part of a URL: `"https://www.youtube.com/results?..."` → `"youtube.com"`.
pub fn host_of(url: &str) -> String {
    let rest = url.trim();
    let rest = rest.split_once("://").map(|(_, r)| r).unwrap_or(rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let host = host.split(':').next().unwrap_or(host);
    host.trim_start_matches("www.")
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

/// Root of a URL: `"https://www.youtube.com/results?..."` → `"https://www.youtube.com"`.
pub fn root_of(url: &str) -> String {
    let trimmed = url.trim();
    let (scheme, rest) = match trimmed.split_once("://") {
        Some((s, r)) => (s, r),
        None => ("https", trimmed),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        trimmed.to_string()
    } else {
        format!("{scheme}://{authority}")
    }
}

/// First word of the query and everything after it (trimmed).
fn split_keyword(query: &str) -> (&str, &str) {
    let q = query.trim_start();
    match q.split_once(char::is_whitespace) {
        Some((k, rest)) => (k, rest.trim()),
        None => (q, ""),
    }
}

/// One Arabic (101) keyboard key → the US-QWERTY key in the same physical position.
fn layout_char(c: char) -> char {
    match c {
        'ض' => 'q', 'ص' => 'w', 'ث' => 'e', 'ق' => 'r', 'ف' => 't', 'غ' => 'y',
        'ع' => 'u', 'ه' => 'i', 'خ' => 'o', 'ح' => 'p', 'ج' => '[', 'د' => ']',
        'ش' => 'a', 'س' => 's', 'ي' => 'd', 'ب' => 'f', 'ل' => 'g', 'ا' => 'h',
        'ت' => 'j', 'ن' => 'k', 'م' => 'l', 'ك' => ';', 'ط' => '\'',
        'ئ' => 'z', 'ء' => 'x', 'ؤ' => 'c', 'ر' => 'v', 'ى' => 'n', 'ة' => 'm',
        'و' => ',', 'ز' => '.', 'ظ' => '/', 'ذ' => '`',
        // shifted forms of the same keys
        'أ' => 'h', 'إ' => 'y', 'آ' => 'm',
        // Arabic-Indic digits sit on the number row
        '١' => '1', '٢' => '2', '٣' => '3', '٤' => '4', '٥' => '5',
        '٦' => '6', '٧' => '7', '٨' => '8', '٩' => '9', '٠' => '0',
        other => other,
    }
}

/// Types text as if it were on a US keyboard: Arabic-keyboard letters become the Latin keys
/// in the same physical position, so a shortcut still matches when typed on an Arabic layout
/// ("غف" → "yt", "شىهةث" → "anime").
pub fn layout_to_latin(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        // The b key types the lam-alef ligature.
        if c == 'ل' && chars.peek() == Some(&'ا') {
            chars.next();
            out.push('b');
            continue;
        }
        out.push(layout_char(c));
    }
    out
}

/// True when `typed` is the shortcut keyword `key` — same text (case-insensitive), or the
/// same physical keys on an Arabic keyboard layout.
fn key_matches(typed: &str, key: &str) -> bool {
    let t = typed.trim();
    let k = key.trim();
    if t.is_empty() || k.is_empty() {
        return false;
    }
    if t.eq_ignore_ascii_case(k) {
        return true;
    }
    let t_lat = layout_to_latin(t);
    let k_lat = layout_to_latin(k);
    !t_lat.is_empty() && t_lat.eq_ignore_ascii_case(&k_lat)
}

/// Index of the shortcut whose keyword is the first word of `query`.
pub fn shortcut_index(query: &str, shortcuts: &[SearchShortcut]) -> Option<usize> {
    let (first, _) = split_keyword(query);
    if first.is_empty() {
        return None;
    }
    shortcuts.iter().position(|s| key_matches(first, &s.key))
}

/// The shortcut whose keyword is the first word of `query`, plus the rest of the text.
pub fn match_shortcut<'a>(
    query: &'a str,
    shortcuts: &'a [SearchShortcut],
) -> Option<(&'a SearchShortcut, &'a str)> {
    let (first, rest) = split_keyword(query);
    if first.is_empty() {
        return None;
    }
    shortcuts
        .iter()
        .find(|s| key_matches(first, &s.key))
        .map(|s| (s, rest))
}

/// URL for a shortcut plus the text typed after its keyword (may be empty).
///
/// - no text → the shortcut's own URL as written (`https://chat.qwen.ai/plugins` opens as-is;
///   a URL with `{q}` falls back to its site root, so `yt` opens YouTube)
/// - with text → the shortcut's URL with `{q}` replaced by the text
pub fn resolve_shortcut(sc: &SearchShortcut, text: &str) -> Option<(String, String)> {
    let raw = sc.url.trim();
    if raw.is_empty() {
        return None;
    }
    let text = text.trim();
    let url = if text.is_empty() {
        if raw.contains(QUERY_PLACEHOLDER) {
            root_of(raw)
        } else {
            raw.to_string()
        }
    } else if raw.contains(QUERY_PLACEHOLDER) {
        raw.replace(QUERY_PLACEHOLDER, &crate::lyrics::url_encode_component(text))
    } else {
        raw.to_string()
    };
    let url = url.trim().to_string();
    if url.is_empty() {
        return None;
    }
    let host = host_of(&url);
    Some((url, host))
}

/// Where the typed query would go: `(url to open, icon host)`. `None` when there is nothing
/// to open (empty query, or a shortcut with no URL).
///
/// - `yt` → the shortcut's own URL (`yt` → YouTube home, `qwen` → the full shortcut URL)
/// - `yt cute cat` → the shortcut's URL with `{q}` replaced by `cute cat`
/// - `cute cat` → the search engine URL with `{q}` replaced by the whole text
pub fn resolve(
    query: &str,
    engine_id: &str,
    shortcuts: &[SearchShortcut],
) -> Option<(String, String)> {
    let q = query.trim();
    if q.is_empty() {
        return None;
    }
    if let Some((sc, rest)) = match_shortcut(q, shortcuts) {
        return resolve_shortcut(sc, rest);
    }
    let (_, template, host) = engine(engine_id);
    let url = template.replace(QUERY_PLACEHOLDER, &crate::lyrics::url_encode_component(q));
    Some((url, host.to_string()))
}

/// Host whose favicon should be shown while typing: the matched shortcut's site, else the
/// search engine's.
pub fn icon_host(query: &str, engine_id: &str, shortcuts: &[SearchShortcut]) -> String {
    if let Some((sc, _)) = match_shortcut(query, shortcuts) {
        let host = host_of(&sc.url);
        if !host.is_empty() {
            return host;
        }
    }
    engine(engine_id).2.to_string()
}

/// Fetches a 64px favicon for `host` (Google's icon service, DuckDuckGo as the fallback).
pub fn fetch_icon(host: &str) -> Option<Vec<u8>> {
    let host = host.trim().trim_start_matches("www.");
    if host.is_empty() || !host.contains('.') {
        return None;
    }
    let urls = [
        format!("https://www.google.com/s2/favicons?sz=64&domain={host}"),
        format!("https://icons.duckduckgo.com/ip3/{host}.ico"),
    ];
    for url in urls {
        if let Some(bytes) = http_get_bytes(&url) {
            if bytes.len() > 32 {
                return Some(bytes);
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn http_get_bytes(url: &str) -> Option<Vec<u8>> {
    use windows::core::{w, PCWSTR};
    use windows::Win32::Networking::WinHttp::*;

    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let (host, path) = match rest.split_once('/') {
        Some((h, p)) => (h.to_string(), format!("/{p}")),
        None => (rest.to_string(), "/".to_string()),
    };
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let agent = wide("Rustamic/1.8 (https://github.com/AndrewQng/DynamicRust)");
    let host_w = wide(&host);
    let path_w = wide(&path);

    unsafe {
        let session = WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let _ = WinHttpSetTimeouts(session, 2500, 2500, 2500, 3500);
        let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), 443, 0);
        if conn.is_null() {
            let _ = WinHttpCloseHandle(session);
            return None;
        }
        let req = WinHttpOpenRequest(
            conn,
            w!("GET"),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return None;
        }
        let mut out: Option<Vec<u8>> = None;
        let no_headers: Option<&[u16]> = None;
        let no_body: Option<*const core::ffi::c_void> = None;
        if WinHttpSendRequest(req, no_headers, no_body, 0, 0, 0).is_ok()
            && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok()
        {
            let mut body: Vec<u8> = Vec::new();
            let mut buf = [0u8; 8192];
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                    break;
                }
                let want = (avail as usize).min(buf.len());
                let mut read: u32 = 0;
                if WinHttpReadData(req, buf.as_mut_ptr() as *mut _, want as u32, &mut read).is_err()
                    || read == 0
                {
                    break;
                }
                body.extend_from_slice(&buf[..read as usize]);
                if body.len() > 512 * 1024 {
                    break;
                }
            }
            if !body.is_empty() {
                out = Some(body);
            }
        }
        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);
        out
    }
}

#[cfg(not(target_os = "windows"))]
fn http_get_bytes(url: &str) -> Option<Vec<u8>> {
    let out = std::process::Command::new("curl")
        .args([
            "-sS",
            "-L",
            "--connect-timeout",
            "3",
            "--max-time",
            "6",
            "--max-filesize",
            "262144",
            "-A",
            "Rustamic/1.8",
            url,
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.is_empty() {
        return None;
    }
    Some(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shortcuts() -> Vec<SearchShortcut> {
        vec![
            SearchShortcut {
                key: "yt".into(),
                url: "https://www.youtube.com/results?search_query={q}".into(),
            },
            SearchShortcut {
                key: "gh".into(),
                url: "https://github.com/search?q={q}".into(),
            },
            SearchShortcut {
                key: "mail".into(),
                url: "https://mail.google.com".into(),
            },
        ]
    }

    #[test]
    fn plain_query_uses_the_selected_engine() {
        let (url, host) = resolve("cute cat video", "google", &shortcuts()).unwrap();
        assert_eq!(url, "https://www.google.com/search?q=cute%20cat%20video");
        assert_eq!(host, "google.com");
        let (url, _) = resolve("cute cat", "bing", &shortcuts()).unwrap();
        assert_eq!(url, "https://www.bing.com/search?q=cute%20cat");
        // Unknown engine ids fall back to Google.
        assert_eq!(engine("nope").0, "Google");
    }

    #[test]
    fn keyword_opens_the_site_or_searches_inside_it() {
        // "yt" alone opens YouTube.
        let (url, host) = resolve("yt", "google", &shortcuts()).unwrap();
        assert_eq!(url, "https://www.youtube.com");
        assert_eq!(host, "youtube.com");
        // "yt cute cat" searches YouTube for the rest of the text.
        let (url, host) = resolve("yt cute cat video", "google", &shortcuts()).unwrap();
        assert_eq!(
            url,
            "https://www.youtube.com/results?search_query=cute%20cat%20video"
        );
        assert_eq!(host, "youtube.com");
        // Keywords are case-insensitive and only the first word counts.
        let (url, _) = resolve("YT cats", "google", &shortcuts()).unwrap();
        assert!(url.starts_with("https://www.youtube.com/results?search_query=cats"));
        // A shortcut without {q} opens its URL as-is.
        let (url, host) = resolve("mail inbox", "google", &shortcuts()).unwrap();
        assert_eq!(url, "https://mail.google.com");
        assert_eq!(host, "mail.google.com");
        // Empty query opens nothing.
        assert!(resolve("   ", "google", &shortcuts()).is_none());
    }

    #[test]
    fn icon_host_previews_the_matched_site_while_typing() {
        let sc = shortcuts();
        assert_eq!(icon_host("", "google", &sc), "google.com");
        assert_eq!(icon_host("cut", "bing", &sc), "bing.com");
        assert_eq!(icon_host("yt", "google", &sc), "youtube.com");
        assert_eq!(icon_host("yt cute", "google", &sc), "youtube.com");
        assert_eq!(icon_host("yts", "google", &sc), "google.com");
    }

    #[test]
    fn shortcut_urls_keep_their_path_and_work_without_a_keyword() {
        let sc = SearchShortcut {
            key: "qwen".into(),
            url: "https://chat.qwen.ai/plugins".into(),
        };
        // A shortcut URL with a path opens exactly as written (no root stripping).
        let (url, host) = resolve("qwen", "google", std::slice::from_ref(&sc)).unwrap();
        assert_eq!(url, "https://chat.qwen.ai/plugins");
        assert_eq!(host, "chat.qwen.ai");
        // A URL with {q} and no text still falls back to the site root (yt → youtube.com).
        let yt = SearchShortcut {
            key: "yt".into(),
            url: "https://www.youtube.com/results?search_query={q}".into(),
        };
        assert_eq!(
            resolve("yt", "google", std::slice::from_ref(&yt)).unwrap().0,
            "https://www.youtube.com"
        );
        // Typed after the keyword (keyword already consumed) → {q} replaced.
        assert_eq!(
            resolve_shortcut(&yt, "cute cat").unwrap().0,
            "https://www.youtube.com/results?search_query=cute%20cat"
        );
        // Empty text on the consumed shortcut → its own URL (root for a {q} template).
        assert_eq!(resolve_shortcut(&yt, "").unwrap().0, "https://www.youtube.com");
        assert_eq!(
            resolve_shortcut(&sc, "").unwrap().0,
            "https://chat.qwen.ai/plugins"
        );
        // A shortcut with no {q} and some text just opens its URL.
        assert_eq!(
            resolve_shortcut(&sc, "anything").unwrap().0,
            "https://chat.qwen.ai/plugins"
        );
    }

    #[test]
    fn shortcuts_typed_on_an_arabic_keyboard_still_match() {
        let sc = shortcuts();
        // "غف" is y-t on the Arabic (101) layout; "شىهةث" is a-n-i-m-e.
        assert_eq!(layout_to_latin("غف"), "yt");
        assert_eq!(layout_to_latin("شىهةث"), "anime");
        let (url, host) = resolve("غف", "google", &sc).unwrap();
        assert_eq!(url, "https://www.youtube.com");
        assert_eq!(host, "youtube.com");
        // The rest of the text is searched as typed (Arabic cats stay Arabic).
        let (url, _) = resolve("غف قطط", "google", &sc).unwrap();
        assert_eq!(
            url,
            "https://www.youtube.com/results?search_query=%D9%82%D8%B7%D8%B7"
        );
        // A Latin keyword typed on the Arabic layout matches too.
        let anime = vec![SearchShortcut {
            key: "anime".into(),
            url: "https://anime.example/search?q={q}".into(),
        }];
        assert_eq!(shortcut_index("شىهةث", &anime), Some(0));
        assert_eq!(shortcut_index("شىهةث ناروتو", &anime), Some(0));
        assert_eq!(shortcut_index("anime", &anime), Some(0));
        assert_eq!(shortcut_index("شىه", &anime), None);
        // The icon preview follows the same rule while typing.
        assert_eq!(icon_host("غف", "google", &sc), "youtube.com");
        // Arabic keywords written as keywords still match as typed.
        let ar = vec![SearchShortcut {
            key: "يوت".into(),
            url: "https://www.youtube.com".into(),
        }];
        assert_eq!(shortcut_index("يوت", &ar), Some(0));
    }

    #[test]
    fn host_and_root_parsing() {
        assert_eq!(host_of("https://www.youtube.com/results?x=1"), "youtube.com");
        assert_eq!(host_of("http://sub.example.co.uk:8080/a"), "sub.example.co.uk");
        assert_eq!(root_of("https://www.youtube.com/results?search_query=x"), "https://www.youtube.com");
        assert_eq!(root_of("github.com/search?q=x"), "https://github.com");
    }
}
