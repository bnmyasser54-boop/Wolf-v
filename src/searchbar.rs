//! Search bar (Ctrl+Space): a small glass pill that takes the keyboard, lets you type a
//! query and opens it in the chosen search engine with Enter. Esc or clicking elsewhere
//! closes it.
//!
//! Three appearance modes come from `AppConfig::search_bar_style` (Pill / Bar / Wide) and
//! the horizontal position from `AppConfig::search_bar_x_offset` (drag the slider in
//! Settings → Search).

use std::time::Instant;

use windows::core::{w, Result, HSTRING};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext5;
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, IDWriteTextFormat, DWRITE_FONT_WEIGHT, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_UNKNOWN;
use windows::Win32::Graphics::Dxgi::{IDXGISwapChain1, DXGI_PRESENT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::config::AppConfig;
use crate::gfx::backdrop::WindowSwapChainComposition;
use crate::gfx::{rgba, GpuContext};
use crate::island::renderer::Rect;
use crate::settings::components::{self, Theme};

/// Blink timer for the text caret.
pub const SEARCHBAR_TIMER_CARET: usize = 0x5B;
/// Height of the search pill in DIPs.
pub const SEARCHBAR_H_DIP: f32 = 46.0;
const MAX_QUERY_CHARS: usize = 256;

pub struct SearchBarWindow {
    pub hwnd: HWND,
    dpi: f32,
    swap_chain: IDXGISwapChain1,
    dc: ID2D1DeviceContext5,
    target_bitmap: Option<windows::Win32::Graphics::Direct2D::ID2D1Bitmap1>,
    _comp: WindowSwapChainComposition,
    dwrite_factory: IDWriteFactory,
    fmt_query: IDWriteTextFormat,
    fmt_engine: IDWriteTextFormat,
    /// Typed query.
    pub text: String,
    /// Caret position as a character index into `text`.
    pub caret: usize,
    pub caret_on: bool,
    /// Ctrl+A: the next typed character replaces the whole query.
    pub select_all: bool,
    /// Current window width in DIPs (so a style change can re-layout).
    width_dip: f32,
    offset_dip: f32,
    px_w: i32,
    px_h: i32,
}

impl SearchBarWindow {
    pub fn create(
        gpu: &GpuContext,
        comp_host: &crate::gfx::backdrop::CompositionHost,
        cfg: &AppConfig,
        wndproc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
    ) -> Result<Self> {
        unsafe {
            let hinst = GetModuleHandleW(None)?;
            let class_name = w!("Wacisland_SearchBar_Class");
            let cursor_ibeam = LoadCursorW(None, IDC_IBEAM)?;
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: hinst.into(),
                hCursor: cursor_ibeam,
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassExW(&wc);

            let width_dip = cfg.search_bar_style.width_dip();
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP,
                class_name,
                &HSTRING::from("Wacisland Search"),
                WS_POPUP | WS_VISIBLE,
                0,
                0,
                (width_dip * 1.0) as i32,
                SEARCHBAR_H_DIP as i32,
                None,
                None,
                hinst,
                None,
            )?;

            let dpi = (GetDpiForWindow(hwnd) as f32).max(96.0);
            let scale = dpi / 96.0;
            let w_px = (width_dip * scale).round() as i32;
            let h_px = (SEARCHBAR_H_DIP * scale).round() as i32;
            let swap_chain = gpu.create_composition_swap_chain(w_px as u32, h_px as u32)?;
            let dc = gpu.create_device_context(dpi)?;
            let target_bitmap = gpu.bind_swap_chain_target(&dc, &swap_chain, dpi)?;
            let comp = WindowSwapChainComposition::new(
                comp_host,
                hwnd,
                &swap_chain,
                w_px as f32,
                h_px as f32,
                dpi,
            )?;
            let fmt_query = gpu.create_text_format(
                "Segoe UI",
                15.0,
                DWRITE_FONT_WEIGHT(500),
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                true,
            )?;
            let fmt_engine = gpu.create_text_format(
                "Segoe UI",
                12.0,
                DWRITE_FONT_WEIGHT(600),
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                false,
            )?;

            Ok(Self {
                hwnd,
                dpi,
                swap_chain,
                dc,
                target_bitmap: Some(target_bitmap),
                _comp: comp,
                dwrite_factory: gpu.dwrite_factory.clone(),
                fmt_query,
                fmt_engine,
                text: String::new(),
                caret: 0,
                caret_on: true,
                select_all: false,
                width_dip,
                offset_dip: cfg.search_bar_x_offset,
                px_w: w_px,
                px_h: h_px,
            })
        }
    }

    /// Places the pill at the top of the island's monitor, horizontally centred plus the
    /// user's left/right offset, and hands it the keyboard.
    pub fn show(&mut self, gpu: &GpuContext, cfg: &AppConfig) {
        self.text.clear();
        self.caret = 0;
        self.select_all = false;
        self.caret_on = true;
        self.place(gpu, cfg);
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(self.hwnd);
            SetTimer(self.hwnd, SEARCHBAR_TIMER_CARET, 500, None);
        }
        self.render(gpu, cfg);
    }

    pub fn hide(&mut self) {
        unsafe {
            let _ = KillTimer(self.hwnd, SEARCHBAR_TIMER_CARET);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    /// Applies the current style width and x offset to the window (and its swap chain).
    fn place(&mut self, gpu: &GpuContext, cfg: &AppConfig) {
        unsafe {
            let dpi = (GetDpiForWindow(self.hwnd) as f32).max(96.0);
            self.dpi = dpi;
            let scale = dpi / 96.0;
            let width_dip = cfg.search_bar_style.width_dip();
            self.width_dip = width_dip;
            self.offset_dip = cfg.search_bar_x_offset;
            let w_px = (width_dip * scale).round().max(1.0) as i32;
            let h_px = (SEARCHBAR_H_DIP * scale).round().max(1.0) as i32;

            let mon = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let (left, top, right) = if GetMonitorInfoW(mon, &mut mi).as_bool() {
                (mi.rcWork.left, mi.rcWork.top, mi.rcWork.right)
            } else {
                (0, 0, 1920)
            };
            let x =
                left + (right - left - w_px) / 2 + (cfg.search_bar_x_offset * scale).round() as i32;
            let y = top + (86.0 * scale).round() as i32;
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w_px, h_px, SWP_NOACTIVATE);

            if w_px != self.px_w || h_px != self.px_h {
                self.px_w = w_px;
                self.px_h = h_px;
                self.dc.SetTarget(None);
                self.target_bitmap = None;
                let _ = self.swap_chain.ResizeBuffers(
                    2,
                    w_px as u32,
                    h_px as u32,
                    DXGI_FORMAT_UNKNOWN,
                    windows::Win32::Graphics::Dxgi::DXGI_SWAP_CHAIN_FLAG(0),
                );
                if let Ok(bmp) = gpu.bind_swap_chain_target(&self.dc, &self.swap_chain, dpi) {
                    self.target_bitmap = Some(bmp);
                }
            }
        }
    }

    pub fn render(&mut self, _gpu: &GpuContext, cfg: &AppConfig) {
        let Some(target_bitmap) = self.target_bitmap.as_ref() else {
            return;
        };
        let theme = Theme::from_dark(cfg.is_dark_effective());
        let w = self.width_dip;
        let h = SEARCHBAR_H_DIP;
        let _paint = components::PaintScope::begin(&self.dc);
        unsafe {
            self.dc.SetTarget(target_bitmap);
            self.dc.BeginDraw();
            self.dc.Clear(None);

            let rect = Rect { x: 0.0, y: 0.0, w, h };
            components::fill_rr(&self.dc, rect, h * 0.5, theme.card_bg);
            components::stroke_rr(&self.dc, rect, h * 0.5, 1.0, rgba(1.0, 1.0, 1.0, 0.12));

            // Engine name on the right.
            let engine_rect = Rect { x: w - 110.0, y: 0.0, w: 96.0, h };
            let engine = match cfg.search_engine {
                crate::config::SearchEngine::Google => "Google",
                crate::config::SearchEngine::Bing => "Bing",
                crate::config::SearchEngine::DuckDuckGo => "DuckDuckGo",
            };
            components::draw_text_raw_s(
                &self.dc,
                engine,
                &self.fmt_engine,
                engine_rect,
                theme.text_muted,
            );

            // Query text (or a placeholder) and the caret.
            let text_rect = Rect { x: 18.0, y: 0.0, w: w - 140.0, h };
            if self.text.is_empty() {
                components::draw_text_raw_s(
                    &self.dc,
                    &crate::i18n::tr("搜索或输入网址…"),
                    &self.fmt_query,
                    text_rect,
                    theme.text_muted,
                );
            } else {
                components::draw_text_raw_s(&self.dc, &self.text, &self.fmt_query, text_rect, theme.text_primary);
            }
            let caret_x = 18.0 + self.measure_query();
            if self.caret_on {
                components::fill_rr(
                    &self.dc,
                    Rect { x: caret_x, y: 12.0, w: 2.0, h: h - 24.0 },
                    1.0,
                    theme.text_primary,
                );
            }

            let _ = self.dc.EndDraw(None, None);
            let _ = self.swap_chain.Present(0, DXGI_PRESENT(0));
            self.dc.SetTarget(None);
        }
    }

    /// Width of the part of the query before the caret, so the caret sits where typing is.
    fn measure_query(&self) -> f32 {
        let prefix: String = self.text.chars().take(self.caret).collect();
        if prefix.is_empty() {
            return 0.0;
        }
        crate::gfx::with_utf16(&prefix, |wide| unsafe {
            match self
                .dwrite_factory
                .CreateTextLayout(wide, &self.fmt_query, 4096.0, SEARCHBAR_H_DIP)
            {
                Ok(layout) => {
                    let mut m = DWRITE_TEXT_METRICS::default();
                    if layout.GetMetrics(&mut m).is_ok() {
                        m.widthIncludingTrailingWhitespace
                    } else {
                        0.0
                    }
                }
                Err(_) => 0.0,
            }
        })
    }

    pub fn caret_chars(&self) -> usize {
        self.text.chars().count()
    }

    pub fn insert_char(&mut self, ch: char) {
        if ch == '\r' || ch == '\n' || ch == '\t' {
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
        let byte = self
            .text
            .char_indices()
            .nth(self.caret)
            .map(|(i, _)| i);
        if let Some(b) = byte {
            self.text.remove(b);
        }
    }

    pub fn move_caret(&mut self, delta: i32) {
        let n = self.caret_chars();
        self.caret = (self.caret as i32 + delta).clamp(0, n as i32) as usize;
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

    /// Opens the query in the default browser. Returns false when there is nothing to open.
    pub fn submit(&self, cfg: &AppConfig) -> bool {
        let q = self.text.trim();
        if q.is_empty() {
            return false;
        }
        let url = cfg.search_engine.search_url(q);
        let wide = HSTRING::from(url.as_str());
        unsafe {
            ShellExecuteW(None, w!("open"), &wide, None, None, SW_SHOW);
        }
        true
    }
}
