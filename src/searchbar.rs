//! Ctrl+Space search bar: the **island pill itself** becomes a search field.
//!
//! Ported from the DynamicRust search bar: a plain text buffer (no caret — typing appends,
//! Backspace pops), keyword shortcuts that are consumed on Space (`yt ` → YouTube), keyword
//! matching that also works when typed on an Arabic keyboard layout (`غف` = `yt`), Ctrl+A
//! select-all, Ctrl+V paste, Enter opens the result, Esc leaves the mode.
//!
//! Everything arrives as `WM_CHAR` (Enter = `\r`, Esc = `\x1b`, Ctrl+A = `\x01`, Ctrl+V = `\x16`).

use windows::core::w;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;

use crate::config::{AppConfig, SearchShortcut};

/// Where the typed text goes in a URL template.
pub const QUERY_PLACEHOLDER: &str = "{q}";
/// Longest query the pill accepts (characters).
pub const MAX_QUERY_CHARS: usize = 160;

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
        'أ' => 'h', 'إ' => 'y', 'آ' => 'm',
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
/// - no text → the shortcut's own URL as written; a URL with `{q}` falls back to its site
///   root, so `yt` opens YouTube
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
        raw.replace(
            QUERY_PLACEHOLDER,
            &crate::config::url_encode_query(text),
        )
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

/// True when the text looks like a URL or a bare domain (`github.com`, `example.com/x`).
fn looks_like_url(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() || t.contains(char::is_whitespace) {
        return false;
    }
    if t.starts_with("http://") || t.starts_with("https://") {
        return true;
    }
    match t.split_once('.') {
        Some((head, tail)) => {
            !head.is_empty()
                && !tail.is_empty()
                && tail
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphanumeric())
                && !t.ends_with('.')
        }
        None => false,
    }
}

/// What Enter would open right now: `(url, icon host)`. `None` when there is nothing to open.
pub fn resolve_query(
    cfg: &AppConfig,
    buf: &str,
    active_shortcut: Option<usize>,
) -> Option<(String, String)> {
    if let Some(idx) = active_shortcut {
        if let Some(sc) = cfg.search_shortcuts.get(idx) {
            return resolve_shortcut(sc, buf);
        }
    }
    if let Some((sc, rest)) = match_shortcut(buf, &cfg.search_shortcuts) {
        return resolve_shortcut(sc, rest);
    }
    let q = buf.trim();
    if q.is_empty() {
        return None;
    }
    let url = if looks_like_url(q) {
        if q.starts_with("http://") || q.starts_with("https://") {
            q.to_string()
        } else {
            format!("https://{q}")
        }
    } else {
        cfg.search_engine.search_url(q)
    };
    let host = host_of(&url);
    Some((url, host))
}

/// Opens a URL in the default browser.
pub fn open_url(url: &str) {
    let wide = windows::core::HSTRING::from(url);
    unsafe {
        ShellExecuteW(None, w!("open"), &wide, None, None, SW_SHOW);
    }
}

/// Opens what the search field currently holds (false when there is nothing to open).
pub fn submit(cfg: &AppConfig, buf: &str, active_shortcut: Option<usize>) -> bool {
    let Some((url, _)) = resolve_query(cfg, buf, active_shortcut) else {
        return false;
    };
    open_url(&url);
    true
}

#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(hwnd: *mut std::ffi::c_void) -> i32;
    fn CloseClipboard() -> i32;
    fn GetClipboardData(format: u32) -> *mut std::ffi::c_void;
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalLock(hmem: *mut std::ffi::c_void) -> *const u16;
    fn GlobalUnlock(hmem: *mut std::ffi::c_void) -> i32;
    fn GlobalSize(hmem: *mut std::ffi::c_void) -> usize;
}

/// Plain text on the clipboard (for Ctrl+V).
fn clipboard_text() -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let handle = GetClipboardData(CF_UNICODETEXT);
        let text = if !handle.is_null() {
            let max_units = (GlobalSize(handle) / std::mem::size_of::<u16>()).min(4096);
            let ptr = GlobalLock(handle);
            if ptr.is_null() {
                None
            } else {
                let mut len = 0usize;
                while len < max_units && *ptr.add(len) != 0 {
                    len += 1;
                }
                let out = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
                let _ = GlobalUnlock(handle);
                Some(out)
            }
        } else {
            None
        };
        let _ = CloseClipboard();
        text
    }
}

/// What a typed character asked the search field to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchAction {
    /// Nothing changed.
    None,
    /// The field changed — redraw.
    Changed,
    /// Enter: open the query.
    Submit,
    /// Esc: leave the search mode.
    Close,
}

/// The search field's contents.
#[derive(Debug, Clone, Default)]
pub struct SearchState {
    pub buf: String,
    /// Shortcut whose keyword was already consumed by a space (`yt `), so the rest is its text.
    pub shortcut: Option<usize>,
    /// Ctrl+A: the next typed key replaces the whole text.
    pub select_all: bool,
}

impl SearchState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Handles one typed character — the DynamicRust model: Enter, Esc, Ctrl+A, Ctrl+V and
    /// Backspace all arrive here as control characters, so no WM_KEYDOWN handling is needed.
    pub fn on_char(&mut self, ch: char, cfg: &AppConfig) -> SearchAction {
        match ch {
            '\r' | '\n' => return SearchAction::Submit,
            '\x1b' => return SearchAction::Close,
            '\x01' => {
                // Ctrl+A: select the whole text (the next key replaces or deletes it).
                if !self.buf.is_empty() {
                    self.select_all = true;
                }
                return SearchAction::Changed;
            }
            '\x08' | '\x7f' => {
                if self.select_all {
                    self.buf.clear();
                    self.select_all = false;
                } else if self.buf.is_empty() {
                    // Backspace on an empty field leaves the consumed keyword mode
                    // (e.g. after "yt "): the bar stays open, back to a plain search.
                    self.shortcut = None;
                } else {
                    self.buf.pop();
                }
                return SearchAction::Changed;
            }
            '\x16' => {
                // Ctrl+V: paste the clipboard text.
                if let Some(text) = clipboard_text() {
                    let clean: String = text
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(MAX_QUERY_CHARS)
                        .collect();
                    if !clean.is_empty() {
                        if self.select_all {
                            self.buf.clear();
                            self.select_all = false;
                        }
                        self.buf.push_str(&clean);
                        self.buf.truncate(
                            self.buf
                                .char_indices()
                                .nth(MAX_QUERY_CHARS)
                                .map(|(i, _)| i)
                                .unwrap_or(self.buf.len()),
                        );
                    }
                }
                return SearchAction::Changed;
            }
            _ => {}
        }
        // Typing "yt" then Space consumes the keyword: the rest of the text is its search.
        if ch == ' ' && !self.select_all && self.shortcut.is_none() {
            if let Some(idx) = shortcut_index(&self.buf, &cfg.search_shortcuts) {
                self.shortcut = Some(idx);
                self.buf.clear();
                return SearchAction::Changed;
            }
        }
        if !ch.is_control() && self.buf.chars().count() < MAX_QUERY_CHARS {
            if self.select_all {
                self.buf.clear();
                self.select_all = false;
            }
            self.buf.push(ch);
            return SearchAction::Changed;
        }
        SearchAction::None
    }

    /// Text shown in the pill: the placeholder hint when nothing is typed.
    pub fn hint<'a>(&self, cfg: &'a AppConfig) -> String {
        if let Some(idx) = self.shortcut {
            if let Some(sc) = cfg.search_shortcuts.get(idx) {
                let host = host_of(&sc.url);
                return format!("Search {host}");
            }
        }
        "Search".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{default_search_shortcuts, AppConfig, SearchEngine};

    fn cfg() -> AppConfig {
        AppConfig::default()
    }

    #[test]
    fn typing_and_backspace_edit_the_buffer() {
        let c = cfg();
        let mut s = SearchState::new();
        for ch in "cat".chars() {
            assert_eq!(s.on_char(ch, &c), SearchAction::Changed);
        }
        assert_eq!(s.buf, "cat");
        s.on_char('\x08', &c);
        assert_eq!(s.buf, "ca");
        // Ctrl+A then a character replaces everything.
        assert_eq!(s.on_char('\x01', &c), SearchAction::Changed);
        s.on_char('d', &c);
        assert_eq!(s.buf, "d");
        assert_eq!(s.on_char('\r', &c), SearchAction::Submit);
        assert_eq!(s.on_char('\x1b', &c), SearchAction::Close);
    }

    #[test]
    fn space_consumes_the_keyword_and_the_rest_is_its_search() {
        let c = cfg();
        let mut s = SearchState::new();
        for ch in "yt ".chars() {
            s.on_char(ch, &c);
        }
        assert!(s.shortcut.is_some(), "keyword consumed on Space");
        assert_eq!(s.buf, "");
        for ch in "cute cat".chars() {
            s.on_char(ch, &c);
        }
        let (url, host) = resolve_query(&c, &s.buf, s.shortcut).unwrap();
        assert_eq!(url, "https://www.youtube.com/results?search_query=cute+cat");
        assert_eq!(host, "youtube.com");
        // Backspace on the empty buffer leaves the keyword mode.
        s.buf.clear();
        s.on_char('\x08', &c);
        assert!(s.shortcut.is_none());
    }

    #[test]
    fn arabic_layout_keywords_match_too() {
        let c = cfg();
        // غف = yt, شىهةث = anime on an Arabic keyboard layout.
        assert_eq!(shortcut_index("غف", &c.search_shortcuts), Some(0));
        assert_eq!(shortcut_index("شىهةث", &c.search_shortcuts), None);
        assert_eq!(layout_to_latin("شىهةث"), "anime");
        let (url, _) = resolve_query(&c, "yt cute cat", None).unwrap();
        assert!(url.contains("youtube.com"));
    }

    #[test]
    fn bare_keyword_opens_the_site_and_urls_open_as_typed() {
        let c = cfg();
        let (url, _) = resolve_query(&c, "yt", None).unwrap();
        assert_eq!(url, "https://www.youtube.com");
        assert_eq!(
            resolve_query(&c, "https://example.com/a?b=1", None).unwrap().0,
            "https://example.com/a?b=1"
        );
        assert_eq!(
            resolve_query(&c, "github.com/rust-lang", None).unwrap().0,
            "https://github.com/rust-lang"
        );
        assert!(resolve_query(&c, "   ", None).is_none());
        let mut bing = AppConfig::default();
        bing.search_engine = SearchEngine::Bing;
        assert!(resolve_query(&bing, "hello", None).unwrap().0.contains("bing.com"));
    }

    #[test]
    fn user_shortcuts_are_used() {
        let mut c = cfg();
        c.search_shortcuts.push(SearchShortcut {
            key: "qm".to_string(),
            url: "https://example.org/q/{q}".to_string(),
        });
        let (url, host) = resolve_query(&c, "qm hello", None).unwrap();
        assert_eq!(url, "https://example.org/q/hello");
        assert_eq!(host, "example.org");
        assert_eq!(c.search_shortcuts.len(), default_search_shortcuts().len() + 1);
    }
}
