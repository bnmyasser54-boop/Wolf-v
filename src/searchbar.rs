//! Search bar state: Ctrl+Space turns the **island pill itself** into a search field
//! (same pill, no separate window, no size change) — type a query, Enter opens it in the
//! chosen search engine, Esc (or clicking anywhere else) leaves the mode.
//!
//! Keyword shortcuts work like a browser address bar: `yt cute cat` searches YouTube,
//! `gh tokio` searches GitHub, and the same keywords also match when typed on an Arabic
//! keyboard layout (`غف cute cat` = `yt cute cat`).

use windows::core::w;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;

use crate::config::AppConfig;

/// Longest query the pill accepts (characters).
pub const MAX_QUERY_CHARS: usize = 160;

/// Keyword shortcuts consumed when the query starts with `<keyword> `.
const KEYWORDS: &[(&str, &str)] = &[
    ("yt", "https://www.youtube.com/results?search_query={}"),
    ("gh", "https://github.com/search?q={}"),
    ("w", "https://en.wikipedia.org/w/index.php?search={}"),
    ("g", "https://www.google.com/search?q={}"),
    ("b", "https://www.bing.com/search?q={}"),
    ("ddg", "https://duckduckgo.com/?q={}"),
];

/// What the pill is showing right now.
#[derive(Debug, Clone, Default)]
pub struct SearchState {
    pub text: String,
    /// Caret position as a character index into `text`.
    pub caret: usize,
    pub caret_on: bool,
    /// Ctrl+A: the next typed character replaces the whole query.
    pub select_all: bool,
}

impl SearchState {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            caret: 0,
            caret_on: true,
            select_all: false,
        }
    }

    pub fn caret_chars(&self) -> usize {
        self.text.chars().count()
    }

    pub fn insert_char(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        if self.select_all {
            self.text.clear();
            self.caret = 0;
            self.select_all = false;
        }
        if self.caret_chars() >= MAX_QUERY_CHARS {
            return;
        }
        let byte = self
            .text
            .char_indices()
            .nth(self.caret)
            .map(|(i, _)| i)
            .unwrap_or(self.text.len());
        self.text.insert(byte, ch);
        self.caret += 1;
        self.caret_on = true;
    }

    pub fn backspace(&mut self) {
        if self.select_all {
            self.text.clear();
            self.caret = 0;
            self.select_all = false;
            return;
        }
        if self.caret == 0 {
            return;
        }
        let byte = self
            .text
            .char_indices()
            .nth(self.caret - 1)
            .map(|(i, _)| i)
            .unwrap_or(0);
        self.text.remove(byte);
        self.caret -= 1;
    }

    pub fn delete(&mut self) {
        if let Some(b) = self.text.char_indices().nth(self.caret).map(|(i, _)| i) {
            self.text.remove(b);
        }
    }

    pub fn move_caret(&mut self, delta: i32) {
        let n = self.caret_chars() as i32;
        self.caret = (self.caret as i32 + delta).clamp(0, n) as usize;
        self.select_all = false;
        self.caret_on = true;
    }

    pub fn home(&mut self) {
        self.caret = 0;
        self.select_all = false;
    }

    pub fn end(&mut self) {
        self.caret = self.caret_chars();
        self.select_all = false;
    }
}

/// Arabic (101) keyboard layout → the QWERTY key the same finger presses, so a keyword
/// typed with the Arabic layout still matches (`غف` = `yt`, `شىهةث` = `anime`).
fn arabic_layout_to_qwerty(c: char) -> char {
    match c {
        'ض' => 'q',
        'ص' => 'w',
        'ث' => 'e',
        'ق' => 'r',
        'ف' => 't',
        'غ' => 'y',
        'ع' => 'u',
        'ه' => 'i',
        'خ' => 'o',
        'ح' => 'p',
        'ش' => 'a',
        'س' => 's',
        'ي' => 'd',
        'ب' => 'f',
        'ل' => 'g',
        'ا' => 'h',
        'ت' => 'j',
        'ن' => 'k',
        'م' => 'l',
        'ئ' => 'z',
        'ء' => 'x',
        'ؤ' => 'c',
        'ر' => 'v',
        'ى' => 'n',
        'ة' => 'm',
        'و' => ',',
        'ز' => '.',
        'ظ' => '/',
        _ => c,
    }
}

/// The keyword a token spells, matching both the Latin and the Arabic layout.
fn keyword_key(token: &str) -> String {
    token
        .chars()
        .map(|c| arabic_layout_to_qwerty(c.to_ascii_lowercase()))
        .collect()
}

fn percent_encode(query: &str) -> String {
    crate::config::url_encode_query(query)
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
    // A dot with something on both sides and no spaces — a bare domain.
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

/// Turns what the user typed into the URL Enter should open.
pub fn resolve_url(cfg: &AppConfig, text: &str) -> Option<String> {
    let q = text.trim();
    if q.is_empty() {
        return None;
    }
    if let Some((token, rest)) = q.split_once(' ') {
        let key = keyword_key(token);
        if let Some((_, template)) = KEYWORDS.iter().find(|(name, _)| *name == key) {
            let rest = rest.trim();
            let target = if rest.is_empty() {
                let _ = template;
                return None;
            } else if looks_like_url(rest) {
                rest.to_string()
            } else {
                percent_encode(rest)
            };
            return Some(template.replace("{}", &target));
        }
    }
    if looks_like_url(q) {
        let url = if q.starts_with("http://") || q.starts_with("https://") {
            q.to_string()
        } else {
            format!("https://{q}")
        };
        return Some(url);
    }
    Some(cfg.search_engine.search_url(q))
}

/// Opens a URL in the default browser.
pub fn open_url(url: &str) {
    let wide = windows::core::HSTRING::from(url);
    unsafe {
        ShellExecuteW(None, w!("open"), &wide, None, None, SW_SHOW);
    }
}

/// Opens the typed query (returns false when there was nothing to open).
pub fn submit(cfg: &AppConfig, text: &str) -> bool {
    let Some(url) = resolve_url(cfg, text) else {
        return false;
    };
    open_url(&url);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AppConfig, SearchEngine};

    #[test]
    fn typing_edits_around_the_caret() {
        let mut s = SearchState::new();
        for c in "cat".chars() {
            s.insert_char(c);
        }
        assert_eq!(s.text, "cat");
        s.move_caret(-1);
        s.insert_char('s');
        assert_eq!(s.text, "cast");
        s.backspace();
        assert_eq!(s.text, "cat");
        s.delete();
        assert_eq!(s.text, "ca");
        s.select_all = true;
        s.insert_char('d');
        assert_eq!(s.text, "d");
        assert_eq!(s.caret, 1);
    }

    #[test]
    fn keywords_work_in_latin_and_arabic_layout() {
        let cfg = AppConfig::default();
        let latin = resolve_url(&cfg, "yt cute cat").unwrap();
        assert_eq!(latin, "https://www.youtube.com/results?search_query=cute+cat");
        // غف = yt on an Arabic keyboard layout.
        let arabic = resolve_url(&cfg, "غف cute cat").unwrap();
        assert_eq!(arabic, latin);
        // شىهةث = anime — no keyword, so it goes to the selected engine.
        let anime = resolve_url(&cfg, "شىهةث").unwrap();
        assert_eq!(anime, cfg.search_engine.search_url("شىهةث"));
    }

    #[test]
    fn urls_open_as_typed_and_plain_text_searches() {
        let cfg = AppConfig::default();
        assert_eq!(
            resolve_url(&cfg, "https://example.com/a?b=1").as_deref(),
            Some("https://example.com/a?b=1")
        );
        assert_eq!(
            resolve_url(&cfg, "github.com/rust-lang").as_deref(),
            Some("https://github.com/rust-lang")
        );
        assert_eq!(
            resolve_url(&cfg, "hello world").unwrap(),
            cfg.search_engine.search_url("hello world")
        );
        assert!(resolve_url(&cfg, "   ").is_none());
        let mut bing = AppConfig::default();
        bing.search_engine = SearchEngine::Bing;
        assert!(resolve_url(&bing, "hello").unwrap().contains("bing.com"));
    }
}
