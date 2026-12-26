#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Vi,
}

impl Lang {
    pub fn from_code(code: &str) -> Self {
        let c = code.trim();
        if c.eq_ignore_ascii_case("vi") || c.eq_ignore_ascii_case("vi-vn") {
            Self::Vi
        } else {
            Self::En
        }
    }
}

#[allow(dead_code)]
pub struct Strings {
    pub app_name: &'static str,
    pub mute: &'static str,
    pub source_media: &'static str,
    pub source_fallback: &'static str,
    pub now_playing: &'static str,
    pub ready_title: &'static str,
    pub playing_windows: &'static str,
    pub ready_sub: &'static str,

    pub studio_title: &'static str,
    pub tab_engine: &'static str,
    pub tab_glass: &'static str,
    pub tab_island: &'static str,

    pub trim_ram: &'static str,
    pub auto: &'static str,
    pub target_fps_title: &'static str,
    pub ram_mode_title: &'static str,
    pub ram_mode_sub: &'static str,
    pub ram_ultra: &'static str,
    pub ram_balanced: &'static str,
    pub ram_perf: &'static str,
    pub anim_speed_title: &'static str,
    pub vsync_title: &'static str,
    pub vsync_sub: &'static str,
    pub pill_uncap: &'static str,
    pub pill_vsync: &'static str,
    pub pill_no_anim: &'static str,
    pub pill_smooth: &'static str,
    pub pill_fps: &'static str,
    pub font_render_title: &'static str,
    pub font_render_sub: &'static str,
    pub sharp_crisp: &'static str,
    pub sharp_smooth: &'static str,
    pub sharp_native: &'static str,
    pub font_family_title: &'static str,
    pub font_family_sub: &'static str,
    pub font_scale_title: &'static str,
    pub font_weight_title: &'static str,

    pub preset_liquid: &'static str,
    pub preset_crystal: &'static str,
    pub preset_frosted: &'static str,
    pub preset_smoked: &'static str,
    pub glass_opacity_title: &'static str,
    pub specular_title: &'static str,
    pub shadow_title: &'static str,
    pub ambient_title: &'static str,
    pub ambient_sub: &'static str,
    pub title_marquee_title: &'static str,
    pub title_marquee_sub: &'static str,
    pub show_app_badge_title: &'static str,
    pub show_app_badge_sub: &'static str,
    pub notif_center_title: &'static str,
    pub notif_center_empty: &'static str,
    pub notif_center_clear: &'static str,
    pub notif_center_jump_hint: &'static str,
    pub accent_title: &'static str,
    pub accent_sub: &'static str,
    pub zodiac_title: &'static str,
    pub material_section: &'static str,
    pub glass_color_section: &'static str,
    pub zodiac_none: &'static str,
    pub zodiac_soon: &'static str,

    pub align_title: &'static str,
    pub align_sub: &'static str,
    pub align_taskbar: &'static str,
    pub align_left: &'static str,
    pub align_center: &'static str,
    pub align_right: &'static str,
    pub hover_open_title: &'static str,
    pub hover_open_sub: &'static str,
    pub hover_delay_title: &'static str,
    pub instant_collapse_title: &'static str,
    pub instant_collapse_sub: &'static str,
    pub auto_collapse_title: &'static str,
    pub auto_collapse_manual: &'static str,
    pub auto_collapse_sub: &'static str,
    pub scale_title: &'static str,
    pub lyrics_title: &'static str,
    pub lyrics_sub: &'static str,
    pub lyrics_icon: &'static str,
    pub lyrics_style_title: &'static str,
    pub lyrics_style_sub: &'static str,
    pub lyrics_width_dyn: &'static str,
    pub lyrics_width_fixed: &'static str,
    pub lyrics_align_title: &'static str,
    pub lyrics_align_sub: &'static str,
    pub lyrics_align_left: &'static str,
    pub lyrics_align_center: &'static str,
    pub lyrics_align_right: &'static str,
    pub lyrics_trans_title: &'static str,
    pub lyrics_trans_sub: &'static str,
    pub trans_fade: &'static str,
    pub trans_slide: &'static str,
    pub trans_karaoke: &'static str,
    pub trans_none: &'static str,
    pub lyrics_speed_title: &'static str,
    pub lyrics_exp_font_title: &'static str,
    pub lyrics_exp_karaoke_title: &'static str,
    pub lyrics_exp_karaoke_sub: &'static str,
    pub lyrics_word_sync_on: &'static str,
    pub lyrics_word_sync_off: &'static str,
    pub lyrics_karaoke_style_title: &'static str,
    pub lyrics_karaoke_style_sub: &'static str,
    pub karaoke_style_soft: &'static str,
    pub karaoke_style_wobble: &'static str,
    pub karaoke_style_am: &'static str,
    pub lyrics_karaoke_speed_title: &'static str,
    pub lyrics_karaoke_speed_sub: &'static str,
    pub karaoke_speed_fast: &'static str,
    pub karaoke_speed_normal: &'static str,
    pub karaoke_speed_slow: &'static str,
    pub lyrics_sources_title: &'static str,
    pub lyrics_src_word: &'static str,
    pub lyrics_src_lines: &'static str,
    pub lyrics_src_none: &'static str,
    pub lyrics_src_checking: &'static str,
    pub lyrics_sources_hint: &'static str,
    pub lyrics_offset_title: &'static str,
    pub lyrics_bt_offset_title: &'static str,
    pub lyrics_bt_auto_title: &'static str,
    pub lyrics_bt_auto_sub: &'static str,
    pub viz_style_title: &'static str,
    pub viz_style_sub: &'static str,
    pub viz_bars: &'static str,
    pub viz_pulse: &'static str,
    pub viz_classic: &'static str,
    pub progress_style_title: &'static str,
    pub progress_style_sub: &'static str,
    pub prog_wavy: &'static str,
    pub prog_slim: &'static str,
    pub island_shape_title: &'static str,
    pub island_shape_sub: &'static str,
    pub shape_pill: &'static str,
    pub shape_notch: &'static str,
    pub ctrl_pass_title: &'static str,
    pub ctrl_pass_sub: &'static str,
    pub auto_hide_edge_title: &'static str,
    pub auto_hide_edge_sub: &'static str,
    pub auto_hide_mode_title: &'static str,
    pub auto_hide_mode_sub: &'static str,
    pub auto_hide_tab_strip: &'static str,
    pub auto_hide_always: &'static str,
    pub keep_expanded_title: &'static str,
    pub keep_expanded_sub: &'static str,
    pub spotify_auth_title: &'static str,
    pub spotify_step1: &'static str,
    pub spotify_step2: &'static str,
    pub spotify_copy_uri: &'static str,
    pub spotify_copied: &'static str,
    pub spotify_connected: &'static str,
    pub spotify_connect: &'static str,
    pub spotify_disconnect: &'static str,
    pub magnetic_snap_title: &'static str,
    pub magnetic_snap_sub: &'static str,
    pub sys_huds_title: &'static str,
    pub sys_huds_sub: &'static str,
    pub shelf_title: &'static str,
    pub shelf_empty: &'static str,
    pub shelf_clear: &'static str,
    pub focus_title: &'static str,
    pub focus_start: &'static str,
    pub focus_pause: &'static str,
    pub focus_reset: &'static str,
    pub focus_done: &'static str,
    pub perf_title: &'static str,
    pub perf_cores: &'static str,
    pub search_placeholder: &'static str,
    pub search_tab_recent: &'static str,
    pub search_tab_playlist: &'static str,
    pub search_tab_up_next: &'static str,
    pub search_empty_recent: &'static str,
    pub search_empty_playlist: &'static str,
    pub search_empty_up_next: &'static str,
    pub search_searching: &'static str,
    pub search_no_results: &'static str,
    pub search_clear: &'static str,
    pub search_shuffle: &'static str,
    pub search_loop: &'static str,
    pub widgets_title: &'static str,
    pub calendar_today: &'static str,
    pub lunar_label: &'static str,
    pub lunar_leap: &'static str,
    pub weather_loading: &'static str,
    pub weather_retry: &'static str,
    pub weather_feels: &'static str,
    pub weather_unit_title: &'static str,
    pub weather_unit_sub: &'static str,
    pub weather_city_title: &'static str,
    pub weather_city_sub: &'static str,
    pub weather_city_auto: &'static str,
    pub prayer_section: &'static str,
    pub prayer_show_title: &'static str,
    pub prayer_show_sub: &'static str,
    pub prayer_rem_title: &'static str,
    pub prayer_rem_sub: &'static str,
    pub prayer_add_title: &'static str,
    pub prayer_add_sub: &'static str,
    pub prayer_active_title: &'static str,
    pub prayer_active_sub: &'static str,
    pub prayer_none: &'static str,
    pub prayer_at_time: &'static str,
    pub prayer_title: &'static str,
    pub prayer_cairo: &'static str,
    pub prayer_next_label: &'static str,
    pub prayer_tomorrow: &'static str,
    pub prayer_countdown_title: &'static str,
    pub prayer_countdown_sub: &'static str,
    pub prayer_cd_always: &'static str,
    pub prayer_cd_before: &'static str,
    pub prayer_cd_off: &'static str,
    pub prayer_pill_secs_title: &'static str,
    pub prayer_pill_secs_sub: &'static str,
    pub prayer_theme_title: &'static str,
    pub prayer_theme_sub: &'static str,
    pub prayer_names_title: &'static str,
    pub prayer_names_sub: &'static str,
    pub prayer_name_en: &'static str,
    pub prayer_name_ar: &'static str,
    pub prayer_chime_title: &'static str,
    pub prayer_chime_sub: &'static str,
    pub tab_search: &'static str,
    pub searchbar_enable_title: &'static str,
    pub searchbar_enable_sub: &'static str,
    pub searchbar_engine_title: &'static str,
    pub searchbar_engine_sub: &'static str,
    pub searchbar_shortcuts_title: &'static str,
    pub searchbar_shortcuts_sub: &'static str,
    pub searchbar_add_btn: &'static str,
    pub searchbar_key_hint: &'static str,
    pub searchbar_url_hint: &'static str,
    pub searchbar_placeholder: &'static str,
    pub searchbar_hint_line: &'static str,
    pub searchbar_compact_title: &'static str,
    pub searchbar_compact_sub: &'static str,
    pub searchbar_short_placeholder: &'static str,
    pub prayer_panel_cd_title: &'static str,
    pub prayer_panel_cd_sub: &'static str,
    pub web_browse_title: &'static str,
    pub web_browse_sub: &'static str,
    pub web_browse_on: &'static str,
    pub web_browse_off: &'static str,
    pub clock_title: &'static str,
    pub clock_sub: &'static str,
    pub clock_shown: &'static str,
    pub clock_hidden: &'static str,
    pub sys_stats_title: &'static str,
    pub sys_stats_sub: &'static str,
    pub telem_metrics_title: &'static str,
    pub telem_metrics_sub: &'static str,
    pub telem_options_title: &'static str,
    pub telem_options_sub: &'static str,
    pub telem_prefix_pill: &'static str,
    pub telem_hot_only_pill: &'static str,
    pub control_center_toggle_title: &'static str,
    pub control_center_toggle_sub: &'static str,
    pub toolbar_btns_title: &'static str,
    pub toolbar_btns_sub: &'static str,
    pub toolbar_more_title: &'static str,
    pub toolbar_more_sub: &'static str,
    pub tb_bell: &'static str,
    pub tb_pin: &'static str,
    pub tb_lock: &'static str,
    pub tb_cc: &'static str,
    pub tb_audio: &'static str,
    pub tb_search: &'static str,
    pub cc_title: &'static str,
    pub cc_brightness: &'static str,
    pub cc_wifi: &'static str,
    pub cc_bluetooth: &'static str,
    pub cc_power_saver: &'static str,
    pub cc_lock_screen: &'static str,
    pub cc_on: &'static str,
    pub cc_off: &'static str,
    pub cc_unavailable: &'static str,
    pub cc_busy: &'static str,
    pub battery_title: &'static str,
    pub battery_sub: &'static str,
    pub privacy_dots_title: &'static str,
    pub privacy_dots_sub: &'static str,
    pub notif_title: &'static str,
    pub notif_sub: &'static str,
    pub notif_duration_title: &'static str,
    pub fullscreen_hide_title: &'static str,
    pub fullscreen_hide_sub: &'static str,
    pub ghost_mode_title: &'static str,
    pub ghost_mode_sub: &'static str,
    pub startup_title: &'static str,
    pub startup_sub: &'static str,
    pub audio_output_title: &'static str,
    pub audio_no_devices: &'static str,
    pub reset_title: &'static str,
    pub reset_sub: &'static str,
    pub reset_btn: &'static str,
    pub settings_search_placeholder: &'static str,
    pub settings_search_no_results: &'static str,

    #[allow(dead_code)]
    pub tray_toggle: &'static str,
    #[allow(dead_code)]
    pub tray_studio: &'static str,
    #[allow(dead_code)]
    pub tray_quit: &'static str,
}

const EN: Strings = Strings {
    app_name: "Rustamic",
    mute: "Mute",
    source_media: "MEDIA",
    source_fallback: "YOUTUBE / MEDIA",
    now_playing: "Now Playing",
    ready_title: "Ready for Music",
    playing_windows: "Playing on Windows",
    ready_sub: "Open YouTube, Spotify, or Edge to auto-connect",

    studio_title: "Rustamic Studio",
    tab_engine: "Engine & Font",
    tab_glass: "Liquid Glass",
    tab_island: "Island Behavior",

    trim_ram: "Trim RAM",
    auto: "Auto",
    target_fps_title: "Target Refresh Rate",
    ram_mode_title: "RAM Mode",
    ram_mode_sub: "Auto idle working-set trim",
    ram_ultra: "Ultra-Low",
    ram_balanced: "Balanced",
    ram_perf: "Perf",
    anim_speed_title: "Animation Speed",
    vsync_title: "VSync & Motion",
    vsync_sub: "VSync locks tear-free native monitor Hz",
    pill_uncap: "Uncap",
    pill_vsync: "VSync",
    pill_no_anim: "No Anim",
    pill_smooth: "Smooth",
    pill_fps: "FPS",
    font_render_title: "Font Rendering",
    font_render_sub: "Native DirectWrite anti-aliasing",
    sharp_crisp: "Crisp",
    sharp_smooth: "Smooth",
    sharp_native: "Native",
    font_family_title: "Font Family",
    font_family_sub: "Built-in crisp typefaces",
    font_scale_title: "Font Size Scale",
    font_weight_title: "Font Weight",

    preset_liquid: "Liquid",
    preset_crystal: "Crystal",
    preset_frosted: "Frosted",
    preset_smoked: "Smoked",
    glass_opacity_title: "Glass Tint Opacity",
    specular_title: "Specular Rim & Sheen",
    shadow_title: "Soft Drop Shadow",
    ambient_title: "Ambient Album Glow",
    ambient_sub: "Tint glass subtly from active media artwork",
    title_marquee_title: "Scrolling Song Title",
    title_marquee_sub: "Smoothly scroll long song titles and artists",
    show_app_badge_title: "Show Media App Badge",
    show_app_badge_sub: "Display player source label above controls",
    notif_center_title: "Notifications",
    notif_center_empty: "No recent notifications",
    notif_center_clear: "Clear",
    notif_center_jump_hint: "Click to switch to app",
    accent_title: "Accent Color",
    accent_sub: "Visualizer, slider & highlights",
    zodiac_title: "Zodiac Glass",
    material_section: "Glass material",
    glass_color_section: "Glass color",
    zodiac_none: "None",
    zodiac_soon: "Soon",

    align_title: "Island Position",
    align_sub: "Drag Island anywhere or pick preset",
    align_taskbar: "Taskbar",
    align_left: "Left",
    align_center: "Top",
    align_right: "Right",
    hover_open_title: "Hover to Auto-Open",
    hover_open_sub: "Expand smoothly when cursor enters pill",
    hover_delay_title: "Hover Open Delay",
    instant_collapse_title: "Instant Collapse on Leave",
    instant_collapse_sub: "Collapse immediately (0ms) when cursor leaves",
    auto_collapse_title: "Auto-Collapse Delay",
    auto_collapse_manual: "Manual collapse only",
    auto_collapse_sub: "Delay after leaving Island",
    scale_title: "Island Scale",
    lyrics_title: "Live Synced Lyrics",
    lyrics_sub: "Synced lyrics for Spotify, Apple Music & YouTube",
    lyrics_icon: "Icon",
    lyrics_style_title: "Compact Lyric Layout",
    lyrics_style_sub: "Visible lines (1-3) & dynamic spring width",
    lyrics_width_dyn: "Auto-Fit",
    lyrics_width_fixed: "Fixed",
    lyrics_align_title: "Lyric Text Alignment",
    lyrics_align_sub: "Align lyrics left, center, or right",
    lyrics_align_left: "Left",
    lyrics_align_center: "Center",
    lyrics_align_right: "Right",
    lyrics_trans_title: "Lyric Transition (1-Line)",
    lyrics_trans_sub: "Text animation when switching sentences",
    trans_fade: "Fade",
    trans_slide: "Slide",
    trans_karaoke: "Karaoke",
    trans_none: "Off",
    lyrics_speed_title: "Lyric Transition Speed",
    lyrics_exp_font_title: "Expanded Lyrics Font Size",
    lyrics_exp_karaoke_title: "Karaoke in Lyrics Page",
    lyrics_exp_karaoke_sub: "Word-by-word highlight on the active line in the lyrics page (Now Playing)",
    lyrics_word_sync_on: "WORD-BY-WORD",
    lyrics_word_sync_off: "LINE-ONLY",
    lyrics_karaoke_style_title: "Karaoke Animation",
    lyrics_karaoke_style_sub: "Soft: feathered sweep edge. Wobble: the sung word nudges right and stretches. Apple Music: each word rises 3px into place as it is sung",
    karaoke_style_soft: "Soft",
    karaoke_style_wobble: "Wobble",
    karaoke_style_am: "Apple Music",
    lyrics_karaoke_speed_title: "Wobble Animation Speed",
    lyrics_karaoke_speed_sub: "How long the word wobble lasts (Wobble style only)",
    karaoke_speed_fast: "Fast",
    karaoke_speed_normal: "Normal",
    karaoke_speed_slow: "Slow",
    lyrics_sources_title: "LYRIC SOURCES",
    lyrics_src_word: "WORD-BY-WORD",
    lyrics_src_lines: "LINES",
    lyrics_src_none: "none",
    lyrics_src_checking: "checking…",
    lyrics_sources_hint: "tap = move to top · drag = reorder",
    lyrics_offset_title: "Lyric Sync Offset",
    lyrics_bt_offset_title: "Lyric Sync (Bluetooth)",
    lyrics_bt_auto_title: "Auto Bluetooth Lyric Offset",
    lyrics_bt_auto_sub: "Switch offset automatically on Bluetooth headphones",
    viz_style_title: "Audio Visualizer",
    viz_style_sub: "Real-time WASAPI spectrum or lightweight classic EQ",
    viz_bars: "Live Bars",
    viz_pulse: "Pulse Orb",
    viz_classic: "Classic",
    progress_style_title: "Progress Bar Style",
    progress_style_sub: "Animated wavy track while playing or sleek slim bar",
    prog_wavy: "Wavy",
    prog_slim: "Slim",
    island_shape_title: "Island Shape",
    island_shape_sub: "Floating pill or top-edge flush Notch (auto-docks to top)",
    shape_pill: "Pill",
    shape_notch: "Notch",
    ctrl_pass_title: "Ctrl + Hover Click-Through",
    ctrl_pass_sub: "Hold Ctrl over Island to dim & click windows behind",
    auto_hide_edge_title: "Auto-Hide at Top Edge",
    auto_hide_edge_sub: "Tuck into a slim top-edge lip when idle & reveal on hover",
    auto_hide_mode_title: "Top-Edge Hide Mode",
    auto_hide_mode_sub: "Edge-Tuck hides when idle; Tab-Strip Dodge hides only near browser tabs",
    auto_hide_tab_strip: "Tab Dodge",
    auto_hide_always: "Edge-Tuck",
    keep_expanded_title: "Keep Expanded View Open",
    keep_expanded_sub: "Pin the expanded Dynamic Island open instead of auto-collapsing",
    spotify_auth_title: "Spotify Login (Premium Only)",
    spotify_step1: "1. Open developer.spotify.com/dashboard -> add Redirect URI:",
    spotify_step2: "2. Paste Client ID (Ctrl+V) below & click Connect:",
    spotify_copy_uri: "Copy URI",
    spotify_copied: "Copied!",
    spotify_connected: "Connected",
    spotify_connect: "Connect",
    spotify_disconnect: "Disconnect",
    magnetic_snap_title: "Magnetic Auto-Snap",
    magnetic_snap_sub: "Snap Island cleanly to top-center, corners & edges when dragging",
    sys_huds_title: "System HUDs (Caps / Bright / BT)",
    sys_huds_sub: "Show Caps/NumLock, brightness & Bluetooth/USB alerts",
    shelf_title: "File Shelf",
    shelf_empty: "Drop files onto Island to pin & drag out anywhere",
    shelf_clear: "Clear",
    focus_title: "Focus Timer",
    focus_start: "Start",
    focus_pause: "Pause",
    focus_reset: "Reset",
    focus_done: "Focus session complete!",
    perf_title: "System Monitor",
    perf_cores: "cores",
    search_placeholder: "Search songs, artists...",
    search_tab_recent: "Recent",
    search_tab_playlist: "Playlist",
    search_tab_up_next: "Up Next",
    search_empty_recent: "No recent tracks yet",
    search_empty_playlist: "Queue songs with + to build a playlist",
    search_empty_up_next: "Open YouTube / YT Music with extension to view queue",
    search_searching: "Searching...",
    search_no_results: "No results found",
    search_clear: "Clear",
    search_shuffle: "Shuffle",
    search_loop: "Loop",
    widgets_title: "Calendar & Weather",
    calendar_today: "Today",
    lunar_label: "Lunar",
    lunar_leap: "Leap",
    weather_loading: "Loading weather...",
    weather_retry: "Tap to retry",
    weather_feels: "Feels",
    weather_unit_title: "Weather Unit (°F)",
    weather_unit_sub: "Display temperature in Fahrenheit instead of Celsius",
    weather_city_title: "Weather City",
    weather_city_sub: "Leave empty for auto (IP), or enter a city name",
    weather_city_auto: "Auto (IP)",
    prayer_section: "Prayer Times — Cairo, Egypt",
    prayer_show_title: "Prayer Times (Cairo)",
    prayer_show_sub: "Next prayer name & time on the compact pill",
    prayer_rem_title: "Prayer Reminders",
    prayer_rem_sub: "Capsule alert before Fajr, Dhuhr, Asr, Maghrib & Isha",
    prayer_add_title: "Add reminder",
    prayer_add_sub: "Tap an offset to add another alert before every prayer",
    prayer_active_title: "Active reminders",
    prayer_active_sub: "Tap a reminder to remove it",
    prayer_none: "No reminders yet",
    prayer_at_time: "At time",
    prayer_title: "Prayer Times",
    prayer_cairo: "Cairo, Egypt",
    prayer_next_label: "Next prayer",
    prayer_tomorrow: "tomorrow",
    prayer_countdown_title: "Pill Countdown",
    prayer_countdown_sub: "Time left until the next adhan on the compact pill",
    prayer_cd_always: "Always",
    prayer_cd_before: "Before prayer",
    prayer_cd_off: "Off",
    prayer_pill_secs_title: "Live Seconds on Pill",
    prayer_pill_secs_sub: "Seconds under 1 hour: 59m 12s, then 45s (off: minutes only)",
    prayer_theme_title: "Prayer Color Follows Song",
    prayer_theme_sub: "Tint the prayer chip & page with the playing song's color, like Now Playing",
    prayer_names_title: "Prayer Names",
    prayer_names_sub: "English (Fajr) or Arabic (الفجر); the pill reads right-to-left in Arabic",
    prayer_name_en: "English",
    prayer_name_ar: "العربية",
    prayer_chime_title: "Prayer Chime",
    prayer_chime_sub: "Short calm chime with each prayer alert",
    tab_search: "Search",
    searchbar_enable_title: "Ctrl+Space Search Bar",
    searchbar_enable_sub: "Press Ctrl+Space to turn the capsule into a search bar",
    searchbar_engine_title: "Search Engine",
    searchbar_engine_sub: "Used when the text does not start with a shortcut keyword",
    searchbar_shortcuts_title: "Shortcut Keywords",
    searchbar_shortcuts_sub: "Keyword then text: yt → YouTube, yt cute cat → search YouTube; {q} = the typed text · an Arabic keyboard layout works too (غف = yt)",
    searchbar_add_btn: "Add shortcut",
    searchbar_key_hint: "key",
    searchbar_url_hint: "https://…?q={q}",
    searchbar_placeholder: "Search the web or type yt …",
    searchbar_hint_line: "Enter = open · Esc = close",
    searchbar_compact_title: "Compact Search Bar",
    searchbar_compact_sub: "Tiny pill: just the icon and a field that grows as you type",
    searchbar_short_placeholder: "Search…",
    prayer_panel_cd_title: "Prayer Page Countdown",
    prayer_panel_cd_sub: "Big live countdown in the Prayer Times page",
    web_browse_title: "Web Browsing Mode",
    web_browse_sub: "Ignore short TikTok, Facebook, Threads & Shorts clips",
    web_browse_on: "On",
    web_browse_off: "Off",
    clock_title: "Idle Clock",
    clock_sub: "Live clock inside collapsed pill",
    clock_shown: "Shown",
    clock_hidden: "Hidden",
    sys_stats_title: "System Telemetry",
    sys_stats_sub: "Live CPU, RAM & GPU usage and temperatures in pill",
    telem_metrics_title: "Telemetry Metrics",
    telem_metrics_sub: "Toggle individual usage (%) and temperature (°C) sensors",
    telem_options_title: "Telemetry Display",
    telem_options_sub: "Component prefixes and thermal threshold filter",
    telem_prefix_pill: "Prefix (C/R/G)",
    telem_hot_only_pill: "Temp > 70°C",
    control_center_toggle_title: "Control Center Tab",
    control_center_toggle_sub: "Quick brightness, Wi-Fi, Bluetooth & power controls in expanded Island",
    toolbar_btns_title: "Toolbar Buttons",
    toolbar_btns_sub: "Show or hide top-right quick icons (Settings stays visible)",
    toolbar_more_title: "More Shortcuts",
    toolbar_more_sub: "Control Center, Audio Output & Search icons in top bar",
    tb_bell: "Bell",
    tb_pin: "Pin",
    tb_lock: "Lock",
    tb_cc: "Controls",
    tb_audio: "Audio",
    tb_search: "Search",
    cc_title: "Control Center",
    cc_brightness: "Brightness",
    cc_wifi: "Wi-Fi",
    cc_bluetooth: "Bluetooth",
    cc_power_saver: "Power Saver",
    cc_lock_screen: "Lock Screen",
    cc_on: "On",
    cc_off: "Off",
    cc_unavailable: "N/A",
    cc_busy: "...",
    battery_title: "Battery Indicator",
    battery_sub: "Show live laptop battery & charging in pill",
    privacy_dots_title: "Camera & Mic Privacy Dots",
    privacy_dots_sub: "Show green/orange indicator when Cam or Mic is active",
    notif_title: "Notification Island Popups",
    notif_sub: "Show Facebook, Instagram, Threads, Messenger & Windows alerts",
    notif_duration_title: "Notification Auto-Dismiss",
    fullscreen_hide_title: "Fullscreen Auto-Hide",
    fullscreen_hide_sub: "Hide automatically during fullscreen games & videos",
    ghost_mode_title: "Ghost Mode (Capture Hide)",
    ghost_mode_sub: "Hide Island from OBS, Discord share & screenshots",
    startup_title: "Start with Windows",
    startup_sub: "Launch Rustamic automatically on login",
    audio_output_title: "Audio Output",
    audio_no_devices: "No output devices found",
    reset_title: "Reset All Settings",
    reset_sub: "Restore default Rustamic configuration",
    reset_btn: "Reset",
    settings_search_placeholder: "Search settings (e.g. notch, lyrics, auto-hide)...",
    settings_search_no_results: "No matching settings found",

    tray_toggle: "Show / Hide",
    tray_studio: "Settings",
    tray_quit: "Quit",
};

const VI: Strings = Strings {
    app_name: "Rustamic",
    mute: "Tắt tiếng",
    source_media: "NHẠC",
    source_fallback: "YOUTUBE / NHẠC",
    now_playing: "Đang phát",
    ready_title: "Sẵn sàng phát nhạc",
    playing_windows: "Đang phát trên Windows",
    ready_sub: "Mở YouTube, Spotify hoặc Edge để tự kết nối",

    studio_title: "Rustamic Studio",
    tab_engine: "Hiệu năng & Font",
    tab_glass: "Kính lỏng",
    tab_island: "Hành vi Island",

    trim_ram: "Dọn RAM",
    auto: "Tự động",
    target_fps_title: "Tần số quét mục tiêu",
    ram_mode_title: "Chế độ RAM",
    ram_mode_sub: "Tự giải phóng RAM khi chờ",
    ram_ultra: "Siêu nhẹ",
    ram_balanced: "Cân bằng",
    ram_perf: "Hiệu năng",
    anim_speed_title: "Tốc độ chuyển động",
    vsync_title: "VSync & Hiệu ứng",
    vsync_sub: "VSync khóa mượt theo Hz màn hình",
    pill_uncap: "Mở khóa",
    pill_vsync: "VSync",
    pill_no_anim: "Tắt động",
    pill_smooth: "Mượt",
    pill_fps: "FPS",
    font_render_title: "Hiển thị chữ",
    font_render_sub: "Khử răng cưa DirectWrite gốc",
    sharp_crisp: "Sắc nét",
    sharp_smooth: "Mịn",
    sharp_native: "Mặc định",
    font_family_title: "Phông chữ",
    font_family_sub: "Chọn kiểu chữ hiển thị",
    font_scale_title: "Cỡ chữ",
    font_weight_title: "Độ đậm chữ",

    preset_liquid: "Thủy tinh",
    preset_crystal: "Pha lê",
    preset_frosted: "Kính mờ",
    preset_smoked: "Kính khói",
    glass_opacity_title: "Độ đục lớp kính",
    specular_title: "Viền sáng kính",
    shadow_title: "Đổ bóng mờ",
    ambient_title: "Ánh nền theo ảnh nhạc",
    ambient_sub: "Hòa màu & làm mờ ảnh bìa nhạc làm nền",
    title_marquee_title: "Chạy chữ tên bài hát",
    title_marquee_sub: "Cuộn ngang mượt khi tên bài hát hoặc ca sĩ dài",
    show_app_badge_title: "Hiện nhãn ứng dụng nhạc",
    show_app_badge_sub: "Hiển thị tên nguồn phát phía trên nút điều khiển",
    notif_center_title: "Thông báo",
    notif_center_empty: "Chưa có thông báo mới",
    notif_center_clear: "Xóa hết",
    notif_center_jump_hint: "Nhấn để mở ứng dụng",
    accent_title: "Màu chủ đạo",
    accent_sub: "Sóng nhạc, thanh trượt & điểm nhấn",
    zodiac_title: "Kính cung hoàng đạo",
    material_section: "Chất liệu kính",
    glass_color_section: "Màu kính",
    zodiac_none: "Chưa chọn",
    zodiac_soon: "Sắp có",

    align_title: "Vị trí Island",
    align_sub: "Kéo thả tự do mọi nơi hoặc chọn nhanh",
    align_taskbar: "Taskbar",
    align_left: "Trái",
    align_center: "Trên",
    align_right: "Phải",
    hover_open_title: "Rê chuột để tự mở",
    hover_open_sub: "Tự mở rộng mượt khi đưa chuột vào",
    hover_delay_title: "Độ trễ mở khi rê",
    instant_collapse_title: "Thu gọn ngay khi rời chuột",
    instant_collapse_sub: "Thu lại lập tức (0ms) khi chuột ra ngoài",
    auto_collapse_title: "Độ trễ tự thu gọn",
    auto_collapse_manual: "Chỉ thu gọn thủ công",
    auto_collapse_sub: "Chờ sau khi rời khỏi Island",
    scale_title: "Kích thước Island",
    lyrics_title: "Lời bài hát trực tiếp",
    lyrics_sub: "Lời đồng bộ cho Spotify, Apple Music & YouTube",
    lyrics_icon: "Icon",
    lyrics_style_title: "Bố cục lời thu gọn",
    lyrics_style_sub: "Số dòng hiển thị (1-3) & tự giãn theo câu",
    lyrics_width_dyn: "Tự giãn",
    lyrics_width_fixed: "Cố định",
    lyrics_align_title: "Căn lề lời bài hát",
    lyrics_align_sub: "Căn chữ sang trái, chính giữa hoặc phải",
    lyrics_align_left: "Trái",
    lyrics_align_center: "Giữa",
    lyrics_align_right: "Phải",
    lyrics_trans_title: "Hiệu ứng đổi câu (1 dòng)",
    lyrics_trans_sub: "Kiểu chuyển chữ giữa các câu nhạc",
    trans_fade: "Mờ dần",
    trans_slide: "Trượt",
    trans_karaoke: "Karaoke",
    trans_none: "Tắt",
    lyrics_speed_title: "Tốc độ chuyển lời",
    lyrics_exp_font_title: "Cỡ chữ Lyrics khi mở rộng",
    lyrics_exp_karaoke_title: "Karaoke trong trang lời bài hát",
    lyrics_exp_karaoke_sub: "Đánh dấu từng từ trên dòng đang hát trong trang lời (Now Playing)",
    lyrics_word_sync_on: "TỪNG TỪ",
    lyrics_word_sync_off: "THEO DÒNG",
    lyrics_karaoke_style_title: "Hiệu ứng karaoke",
    lyrics_karaoke_style_sub: "Soft: mép quét mờ. Wobble: từ đang hát nhích sang phải và giãn ra. Apple Music: mỗi từ nâng lên 3px khi được hát",
    karaoke_style_soft: "Soft",
    karaoke_style_wobble: "Wobble",
    karaoke_style_am: "Apple Music",
    lyrics_karaoke_speed_title: "Tốc độ hiệu ứng Wobble",
    lyrics_karaoke_speed_sub: "Thời gian hiệu ứng wobble của từ (chỉ kiểu Wobble)",
    karaoke_speed_fast: "Nhanh",
    karaoke_speed_normal: "Vừa",
    karaoke_speed_slow: "Chậm",
    lyrics_sources_title: "NGUỒN LỜI BÀI HÁT",
    lyrics_src_word: "TỪNG TỪ",
    lyrics_src_lines: "THEO DÒNG",
    lyrics_src_none: "không có",
    lyrics_src_checking: "đang kiểm tra…",
    lyrics_sources_hint: "bấm = lên đầu · kéo = đổi thứ tự",
    lyrics_offset_title: "Tinh chỉnh trễ lời",
    lyrics_bt_offset_title: "Trễ lời (Bluetooth)",
    lyrics_bt_auto_title: "Tự bù trễ tai nghe Bluetooth",
    lyrics_bt_auto_sub: "Tự đổi mức trễ lời khi đeo tai nghe Bluetooth",
    viz_style_title: "Sóng nhạc (Visualizer)",
    viz_style_sub: "Sóng nhạc nhảy theo âm thanh WASAPI thật hoặc cổ điển",
    viz_bars: "Sóng thật",
    viz_pulse: "Nhịp Pulse",
    viz_classic: "Cổ điển",
    progress_style_title: "Kiểu thanh tiến trình",
    progress_style_sub: "Gợn sóng mềm khi phát nhạc hoặc thanh mảnh tối giản",
    prog_wavy: "Gợn sóng",
    prog_slim: "Mảnh",
    island_shape_title: "Kiểu dáng Đảo (Pill / Tai thỏ)",
    island_shape_sub: "Viên thuốc nổi (Pill) hoặc Tai thỏ sát mép trên (Notch)",
    shape_pill: "Pill",
    shape_notch: "Tai thỏ",
    ctrl_pass_title: "Giữ Ctrl để bấm xuyên Đảo",
    ctrl_pass_sub: "Giữ phím Ctrl khi rê chuột để làm mờ & click phía sau",
    auto_hide_edge_title: "Tự ẩn sát mép trên",
    auto_hide_edge_sub: "Thu thành thanh mỏng sát mép trên khi rảnh, rê chuột vào sẽ hiện",
    auto_hide_mode_title: "Chế độ ẩn sát mép",
    auto_hide_mode_sub: "Luôn ẩn sát mép khi rảnh, hoặc chỉ né khi rê chuột lên thanh tab",
    auto_hide_tab_strip: "Né Tab",
    auto_hide_always: "Luôn ẩn",
    keep_expanded_title: "Giữ nguyên màn mở rộng",
    keep_expanded_sub: "Ghim cố định giao diện mở rộng của Đảo, không tự thu gọn khi rời chuột",
    spotify_auth_title: "Đăng nhập Spotify (Premium Only)",
    spotify_step1: "1. Vào developer.spotify.com/dashboard -> thêm Redirect URI:",
    spotify_step2: "2. Dán Client ID (Ctrl+V) vào ô dưới rồi bấm Đăng nhập:",
    spotify_copy_uri: "Copy URI",
    spotify_copied: "Đã copy!",
    spotify_connected: "Đã kết nối",
    spotify_connect: "Đăng nhập",
    spotify_disconnect: "Ngắt kết nối",
    magnetic_snap_title: "Tự hút cạnh & giữa (Auto-Snap)",
    magnetic_snap_sub: "Tự bắt dính vào giữa trên, các góc & mép màn hình khi kéo",
    sys_huds_title: "HUD Hệ thống (Caps / Sáng / BT)",
    sys_huds_sub: "Báo Caps/NumLock, độ sáng laptop & kết nối USB/Bluetooth",
    shelf_title: "Khay File",
    shelf_empty: "Kéo thả file lên Đảo để ghim & kéo gửi đi mọi nơi",
    shelf_clear: "Xóa hết",
    focus_title: "Hẹn giờ Tập trung",
    focus_start: "Bắt đầu",
    focus_pause: "Tạm dừng",
    focus_reset: "Đặt lại",
    focus_done: "Hoàn thành phiên tập trung!",
    perf_title: "Hiệu năng máy",
    perf_cores: "nhân",
    search_placeholder: "Tìm bài hát, ca sĩ...",
    search_tab_recent: "Gần đây",
    search_tab_playlist: "Danh sách",
    search_tab_up_next: "Tiếp theo",
    search_empty_recent: "Chưa có bài hát gần đây",
    search_empty_playlist: "Bấm + để thêm bài vào danh sách phát",
    search_empty_up_next: "Mở YouTube / YT Music kèm tiện ích để xem hàng đợi",
    search_searching: "Đang tìm kiếm...",
    search_no_results: "Không tìm thấy kết quả",
    search_clear: "Xóa",
    search_shuffle: "Trộn",
    search_loop: "Lặp",
    widgets_title: "Lịch & Thời tiết",
    calendar_today: "Hôm nay",
    lunar_label: "Âm lịch",
    lunar_leap: "nhuận",
    weather_loading: "Đang tải thời tiết...",
    weather_retry: "Bấm để thử lại",
    weather_feels: "Cảm giác",
    weather_unit_title: "Đơn vị thời tiết (°F)",
    weather_unit_sub: "Hiển thị nhiệt độ theo độ F thay vì độ C",
    weather_city_title: "Thành phố thời tiết",
    weather_city_sub: "Để trống để tự động theo IP, hoặc nhập tên thành phố",
    weather_city_auto: "Tự động (IP)",
    prayer_section: "Giờ cầu nguyện — Cairo, Ai Cập",
    prayer_show_title: "Giờ cầu nguyện (Cairo)",
    prayer_show_sub: "Hiện tên giờ cầu nguyện kế tiếp và thời gian trên thanh thu gọn",
    prayer_rem_title: "Nhắc trước giờ cầu nguyện",
    prayer_rem_sub: "Báo bằng capsule trước Fajr, Dhuhr, Asr, Maghrib và Isha",
    prayer_add_title: "Thêm nhắc nhở",
    prayer_add_sub: "Bấm một mốc để thêm cảnh báo trước mỗi giờ cầu nguyện",
    prayer_active_title: "Nhắc nhở đang bật",
    prayer_active_sub: "Bấm vào một nhắc nhở để xóa",
    prayer_none: "Chưa có nhắc nhở",
    prayer_at_time: "Đúng giờ",
    prayer_title: "Giờ cầu nguyện",
    prayer_cairo: "Cairo, Ai Cập",
    prayer_next_label: "Giờ cầu nguyện kế tiếp",
    prayer_tomorrow: "ngày mai",
    prayer_countdown_title: "Đếm ngược trên thanh",
    prayer_countdown_sub: "Thời gian còn lại đến giờ cầu nguyện kế tiếp trên thanh thu gọn",
    prayer_cd_always: "Luôn luôn",
    prayer_cd_before: "Trước giờ cầu nguyện",
    prayer_cd_off: "Tắt",
    prayer_pill_secs_title: "Giây trực tiếp trên thanh",
    prayer_pill_secs_sub: "Hiện giây khi còn dưới 1 giờ: 59m 12s, rồi 45s (tắt: chỉ phút)",
    prayer_theme_title: "Màu cầu nguyện theo bài hát",
    prayer_theme_sub: "Lấy màu từ bài đang phát cho chip và trang cầu nguyện, như bảng Đang phát",
    prayer_names_title: "Tên giờ cầu nguyện",
    prayer_names_sub: "Tiếng Anh (Fajr) hoặc tiếng Ả Rập (الفجر); thanh thu gọn đọc từ phải sang trái",
    prayer_name_en: "English",
    prayer_name_ar: "العربية",
    prayer_chime_title: "Chuông cầu nguyện",
    prayer_chime_sub: "Tiếng chuông ngắn, nhẹ nhàng cùng mỗi lần nhắc cầu nguyện",
    tab_search: "Tìm kiếm",
    searchbar_enable_title: "Thanh tìm kiếm Ctrl+Space",
    searchbar_enable_sub: "Nhấn Ctrl+Space để biến capsule thành thanh tìm kiếm",
    searchbar_engine_title: "Công cụ tìm kiếm",
    searchbar_engine_sub: "Dùng khi nội dung không bắt đầu bằng một từ tắt",
    searchbar_shortcuts_title: "Từ tắt",
    searchbar_shortcuts_sub: "Từ tắt rồi nội dung: yt → YouTube, yt cute cat → tìm trên YouTube; {q} = nội dung · bàn phím Ả Rập cũng khớp (غف = yt)",
    searchbar_add_btn: "Thêm từ tắt",
    searchbar_key_hint: "từ tắt",
    searchbar_url_hint: "https://…?q={q}",
    searchbar_placeholder: "Tìm kiếm web hoặc gõ yt …",
    searchbar_hint_line: "Enter = mở · Esc = đóng",
    searchbar_compact_title: "Thanh tìm kiếm thu gọn",
    searchbar_compact_sub: "Capsule nhỏ: chỉ biểu tượng và ô nhập rộng dần khi gõ",
    searchbar_short_placeholder: "Tìm…",
    prayer_panel_cd_title: "Đếm ngược trong trang cầu nguyện",
    prayer_panel_cd_sub: "Đồng hồ đếm ngược lớn trong trang Giờ cầu nguyện",
    web_browse_title: "Chế độ lướt web",
    web_browse_sub: "Tự bỏ qua âm thanh lướt TikTok, Facebook, Threads, Shorts",
    web_browse_on: "Bật",
    web_browse_off: "Tắt",
    clock_title: "Đồng hồ thu gọn",
    clock_sub: "Hiện giờ trực tiếp khi thu gọn",
    clock_shown: "Hiện",
    clock_hidden: "Ẩn",
    sys_stats_title: "Giám sát hệ thống",
    sys_stats_sub: "Hiển thị tải & nhiệt độ CPU, RAM, GPU trên thanh thu gọn",
    telem_metrics_title: "Chỉ số hiển thị",
    telem_metrics_sub: "Bật/tắt từng cảm biến tải (%) và nhiệt độ (°C)",
    telem_options_title: "Tùy chọn hiển thị",
    telem_options_sub: "Nhãn viết tắt linh kiện và lọc nhiệt độ cao",
    telem_prefix_pill: "Nhãn (C/R/G)",
    telem_hot_only_pill: "Nóng > 70°C",
    control_center_toggle_title: "Trung tâm điều khiển",
    control_center_toggle_sub: "Chỉnh nhanh độ sáng, Wi-Fi, Bluetooth & nguồn khi mở rộng Đảo",
    toolbar_btns_title: "Nút thanh công cụ",
    toolbar_btns_sub: "Ẩn/hiện các nút tròn góc phải (Cài đặt luôn hiển thị)",
    toolbar_more_title: "Nút nhanh khác",
    toolbar_more_sub: "Nút Điều khiển, Đầu ra âm thanh & Tìm kiếm ở thanh trên",
    tb_bell: "Thông báo",
    tb_pin: "Ghim",
    tb_lock: "Khóa",
    tb_cc: "Điều khiển",
    tb_audio: "Âm thanh",
    tb_search: "Tìm kiếm",
    cc_title: "Điều khiển",
    cc_brightness: "Độ sáng",
    cc_wifi: "Wi-Fi",
    cc_bluetooth: "Bluetooth",
    cc_power_saver: "Tiết kiệm pin",
    cc_lock_screen: "Khóa màn hình",
    cc_on: "Bật",
    cc_off: "Tắt",
    cc_unavailable: "Không hỗ trợ",
    cc_busy: "...",
    battery_title: "Hiển thị pin Laptop",
    battery_sub: "Hiện % pin & trạng thái sạc khi thu gọn",
    privacy_dots_title: "Chấm báo Camera & Mic",
    privacy_dots_sub: "Hiện chấm xanh/cam khi ứng dụng dùng Cam hoặc Mic",
    notif_title: "Thông báo kiểu Dynamic Island",
    notif_sub: "Hiện thông báo Facebook, Instagram, Threads, Messenger & Windows",
    notif_duration_title: "Tự ẩn thông báo sau",
    fullscreen_hide_title: "Tự ẩn khi Fullscreen",
    fullscreen_hide_sub: "Tự động ẩn khi chơi game hoặc xem phim toàn màn hình",
    ghost_mode_title: "Chế độ Ẩn danh (Ghost)",
    ghost_mode_sub: "Ẩn Island khỏi chia sẻ màn hình, OBS & ảnh chụp",
    startup_title: "Khởi động cùng Windows",
    startup_sub: "Tự động mở Rustamic khi bật máy",
    audio_output_title: "Thiết bị phát âm thanh",
    audio_no_devices: "Không tìm thấy loa / tai nghe",
    reset_title: "Khôi phục mặc định",
    reset_sub: "Đưa toàn bộ cài đặt Rustamic về ban đầu",
    reset_btn: "Đặt lại",
    settings_search_placeholder: "Tìm cài đặt (vd: tai thỏ, lyrics, ẩn mép)...",
    settings_search_no_results: "Không tìm thấy cài đặt phù hợp",

    tray_toggle: "Hiện / Ẩn",
    tray_studio: "Cài đặt",
    tray_quit: "Thoát",
};

pub fn tr(lang: Lang) -> &'static Strings {
    match lang {
        Lang::En => &EN,
        Lang::Vi => &VI,
    }
}

pub fn target_fps_sub(lang: Lang, configured: u32, detected: u32) -> String {
    if configured == 0 {
        match lang {
            Lang::En => format!("Auto-matched to {detected}Hz monitor"),
            Lang::Vi => format!("Tự khớp màn hình {detected}Hz"),
        }
    } else {
        match lang {
            Lang::En => format!("Custom target: {configured}Hz (0 = Auto)"),
            Lang::Vi => format!("Tùy chỉnh: {configured}Hz (0 = Tự động)"),
        }
    }
}

pub fn anim_speed_sub(lang: Lang, speed: f32) -> String {
    match lang {
        Lang::En => format!("Spring snappiness ({speed:.2}x)"),
        Lang::Vi => format!("Độ nảy lò xo ({speed:.2}x)"),
    }
}

pub fn lyrics_exp_font_sub(lang: Lang, pct: f32) -> String {
    match lang {
        Lang::En => format!("Independent hover/expanded lyrics scale ({pct:.0}%)"),
        Lang::Vi => format!("Tỷ lệ cỡ chữ riêng cho lyrics khi rê chuột mở rộng ({pct:.0}%)"),
    }
}

pub fn lyrics_speed_sub(lang: Lang, speed: f32) -> String {
    match lang {
        Lang::En => format!("Sentence transition pace ({speed:.2}x)"),
        Lang::Vi => format!("Nhịp hiệu ứng đổi câu ({speed:.2}x)"),
    }
}

pub fn lyrics_offset_sub(lang: Lang, secs: f32) -> String {
    let sign = if secs > 0.01 { "+" } else { "" };
    match lang {
        Lang::En => format!("Delay/advance lyrics vs audio ({sign}{secs:.1}s)"),
        Lang::Vi => format!("Tăng (+) nếu lời nhanh hơn nhạc ({sign}{secs:.1}s)"),
    }
}

pub fn font_scale_sub(lang: Lang, pct: f32) -> String {
    match lang {
        Lang::En => format!("DirectWrite vector scale ({pct:.0}%)"),
        Lang::Vi => format!("Tỷ lệ chữ vector ({pct:.0}%)"),
    }
}

pub fn font_weight_sub(lang: Lang, w: u16) -> String {
    match lang {
        Lang::En => format!("Stroke weight ({w})"),
        Lang::Vi => format!("Độ dày nét chữ ({w})"),
    }
}

pub fn glass_opacity_sub(lang: Lang, pct: f32) -> String {
    match lang {
        Lang::En => format!("Translucency balance ({pct:.0}%)"),
        Lang::Vi => format!("Cân bằng độ trong suốt ({pct:.0}%)"),
    }
}

pub fn specular_sub(lang: Lang, pct: f32) -> String {
    match lang {
        Lang::En => format!("Glass border highlight ({pct:.0}%)"),
        Lang::Vi => format!("Độ bóng cạnh viền ({pct:.0}%)"),
    }
}

pub fn shadow_sub(lang: Lang, pct: f32) -> String {
    if pct <= 0.5 {
        match lang {
            Lang::En => "Off (no drop shadow)".to_string(),
            Lang::Vi => "Tắt (không có bóng)".to_string(),
        }
    } else {
        match lang {
            Lang::En => format!("Smooth diffused blur ({pct:.0}%)"),
            Lang::Vi => format!("Bóng mờ mịn không viền ({pct:.0}%)"),
        }
    }
}

pub fn hover_delay_sub(lang: Lang, ms: u32) -> String {
    match lang {
        Lang::En => format!("Wait before expanding ({ms}ms)"),
        Lang::Vi => format!("Chờ trước khi mở ({ms}ms)"),
    }
}

pub fn island_scale_sub(lang: Lang, pct: f32) -> String {
    match lang {
        Lang::En => format!("Crisp Direct2D vector zoom ({pct:.0}%)"),
        Lang::Vi => format!("Phóng to/thu nhỏ sắc nét ({pct:.0}%)"),
    }
}

pub fn notif_duration_sub(lang: Lang, secs: u32) -> String {
    match lang {
        Lang::En => format!("Auto-dismiss notification banner after {secs}s"),
        Lang::Vi => format!("Tự bỏ qua banner thông báo sau {secs} giây"),
    }
}

/// Display name of a zodiac sign id (falls back to the id itself).
pub fn zodiac_name(lang: Lang, id: &str) -> &'static str {
    const NAMES: [(&str, &str, &str); 12] = [
        ("aquarius", "Aquarius", "Bảo Bình"),
        ("pisces", "Pisces", "Song Ngư"),
        ("aries", "Aries", "Bạch Dương"),
        ("taurus", "Taurus", "Kim Ngưu"),
        ("gemini", "Gemini", "Song Tử"),
        ("cancer", "Cancer", "Cự Giải"),
        ("leo", "Leo", "Sư Tử"),
        ("virgo", "Virgo", "Xử Nữ"),
        ("libra", "Libra", "Thiên Bình"),
        ("scorpio", "Scorpio", "Bọ Cạp"),
        ("sagittarius", "Sagittarius", "Nhân Mã"),
        ("capricorn", "Capricorn", "Ma Kết"),
    ];
    NAMES
        .iter()
        .find(|n| n.0 == id)
        .map(|n| match lang {
            Lang::En => n.1,
            Lang::Vi => n.2,
        })
        .unwrap_or("?")
}

pub fn zodiac_element(lang: Lang, e: crate::zodiac::Element) -> &'static str {
    use crate::zodiac::Element::*;
    match (lang, e) {
        (Lang::En, Fire) => "Fire",
        (Lang::En, Earth) => "Earth",
        (Lang::En, Air) => "Air",
        (Lang::En, Water) => "Water",
        (Lang::Vi, Fire) => "Lửa",
        (Lang::Vi, Earth) => "Đất",
        (Lang::Vi, Air) => "Khí",
        (Lang::Vi, Water) => "Nước",
    }
}

/// "20/1 – 18/2 · Khí" style meta line for a picker tile. `numeric` swaps English month names
/// for "10/23–11/21" (the picker uses it for the whole grid when a named line would not fit, so
/// tiles stay consistent); `with_element: false` drops the element as the last resort.
pub fn zodiac_meta(lang: Lang, sign: &crate::zodiac::ZodiacSign, numeric: bool, with_element: bool) -> String {
    const MON: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let ((sm, sd), (em, ed)) = (sign.start, sign.end);
    let dates = match lang {
        Lang::En if numeric => format!("{sm}/{sd}–{em}/{ed}"),
        Lang::En => format!(
            "{} {sd}–{} {ed}",
            MON[(sm as usize).saturating_sub(1) % 12],
            MON[(em as usize).saturating_sub(1) % 12]
        ),
        Lang::Vi => format!("{sd}/{sm} – {ed}/{em}"),
    };
    if with_element {
        format!("{dates} · {}", zodiac_element(lang, sign.element))
    } else {
        dates
    }
}

/// Sub-line of the zodiac row: the sign is a tint over the selected material.
pub fn zodiac_tint_sub(lang: Lang, material: &str) -> String {
    match lang {
        Lang::Vi => format!("Phủ màu cung lên chất liệu {material}"),
        _ => format!("Sign color over {material} glass"),
    }
}

/// Capsule alert text for a prayer reminder: "Fajr in 15 min", "Fajr time now".
pub fn prayer_hud_text(lang: Lang, prayer: &str, minutes_before: u32) -> String {
    match lang {
        Lang::Vi => {
            if minutes_before == 0 {
                format!("Đã đến giờ {prayer}")
            } else {
                format!("{prayer} sau {}", crate::prayer::format_lead(minutes_before))
            }
        }
        _ => {
            if minutes_before == 0 {
                format!("{prayer} time now")
            } else {
                format!("{prayer} in {}", crate::prayer::format_lead(minutes_before))
            }
        }
    }
}

/// Countdown label: "Maghrib in 1h 24m", or "Maghrib now" in the last minute.
pub fn prayer_countdown_text(lang: Lang, prayer: &str, secs: i64) -> String {
    if secs < 60 {
        return match lang {
            Lang::Vi => format!("{prayer} bây giờ"),
            _ => format!("{prayer} now"),
        };
    }
    let cd = crate::prayer::format_countdown(secs);
    match lang {
        Lang::Vi => format!("{prayer} sau {cd}"),
        _ => format!("{prayer} in {cd}"),
    }
}

/// Countdown label with seconds: "Fajr in 7h 39m 12s" (live pill countdown).
pub fn prayer_countdown_text_secs(lang: Lang, prayer: &str, secs: i64) -> String {
    if secs <= 0 {
        return match lang {
            Lang::Vi => format!("{prayer} bây giờ"),
            _ => format!("{prayer} now"),
        };
    }
    let cd = crate::prayer::format_countdown_seconds(secs);
    match lang {
        Lang::Vi => format!("{prayer} sau {cd}"),
        _ => format!("{prayer} in {cd}"),
    }
}

/// Arabic pill countdown: "الفجر بعد 7h 39m", "الفجر بعد 59m 12s", "الفجر الآن".
pub fn prayer_countdown_ar(name: &str, secs: i64, with_seconds: bool) -> String {
    if secs <= 0 || (!with_seconds && secs < 60) {
        return format!("{name} الآن");
    }
    let cd = if with_seconds {
        crate::prayer::format_countdown_seconds(secs)
    } else {
        crate::prayer::format_countdown(secs)
    };
    format!("{name} بعد {cd}")
}

/// Arabic lead time for the capsule alert: "15 دقيقة", "ساعة", "ساعة و 30 دقيقة".
pub fn arabic_lead(minutes: u32) -> String {
    if minutes < 60 {
        return format!("{minutes} دقيقة");
    }
    let (h, m) = (minutes / 60, minutes % 60);
    let hours = if h == 1 {
        "ساعة".to_string()
    } else {
        format!("{h} ساعات")
    };
    if m == 0 {
        hours
    } else {
        format!("{hours} و {m} دقيقة")
    }
}

/// Arabic capsule alert: "الفجر بعد 15 دقيقة" / "حان وقت الفجر".
pub fn prayer_hud_ar(name: &str, minutes_before: u32) -> String {
    if minutes_before == 0 {
        format!("حان وقت {name}")
    } else {
        format!("{name} بعد {}", arabic_lead(minutes_before))
    }
}

/// Placeholder while a shortcut keyword is active: "Search youtube.com".
pub fn searchbar_site_placeholder(lang: Lang, site: &str) -> String {
    match lang {
        Lang::Vi => format!("Tìm trên {site}"),
        _ => format!("Search {site}"),
    }
}

/// Reminder offset pill label: "15 min", "1h 30m", "At time".
pub fn prayer_lead_label(lang: Lang, minutes: u32) -> String {
    if minutes == 0 {
        return match lang {
            Lang::Vi => "Đúng giờ",
            _ => "At time",
        }
        .to_string();
    }
    crate::prayer::format_lead(minutes)
}

/// Compact offset pill label used to add a reminder: "30m", "1h", "At time".
pub fn prayer_preset_label(lang: Lang, minutes: u32) -> String {
    if minutes == 0 {
        return match lang {
            Lang::Vi => "Đúng giờ",
            _ => "At time",
        }
        .to_string();
    }
    crate::prayer::format_lead_short(minutes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zodiac_meta_formats() {
        let sco = crate::zodiac::sign("scorpio").unwrap();
        assert_eq!(zodiac_meta(Lang::En, sco, false, true), "Oct 23–Nov 21 · Water");
        assert_eq!(zodiac_meta(Lang::En, sco, true, true), "10/23–11/21 · Water");
        assert_eq!(zodiac_meta(Lang::En, sco, true, false), "10/23–11/21");
        // Vietnamese and Chinese are numeric either way.
        assert_eq!(zodiac_meta(Lang::Vi, sco, false, true), zodiac_meta(Lang::Vi, sco, true, true));
        assert_eq!(zodiac_meta(Lang::Vi, sco, true, true), "23/10 – 21/11 · Nước");
    }

    #[test]
    fn prayer_countdown_text_formats_hours_and_the_last_minute() {
        assert_eq!(
            prayer_countdown_text(Lang::En, "Fajr", 3 * 3600 + 10 * 60),
            "Fajr in 3h 10m"
        );
        assert_eq!(prayer_countdown_text(Lang::En, "Fajr", 20), "Fajr now");
        assert_eq!(prayer_countdown_text(Lang::Vi, "Fajr", 20), "Fajr bây giờ");
        assert_eq!(
            prayer_countdown_text_secs(Lang::En, "Fajr", 7 * 3600 + 39 * 60 + 12),
            "Fajr in 7h 39m"
        );
        assert_eq!(
            prayer_countdown_text_secs(Lang::En, "Fajr", 59 * 60 + 12),
            "Fajr in 59m 12s"
        );
        assert_eq!(prayer_countdown_text_secs(Lang::En, "Fajr", 45), "Fajr in 45s");
        assert_eq!(prayer_countdown_text_secs(Lang::En, "Fajr", 0), "Fajr now");
        assert_eq!(prayer_hud_text(Lang::En, "Fajr", 15), "Fajr in 15 min");
        assert_eq!(prayer_hud_text(Lang::En, "Fajr", 0), "Fajr time now");
    }

    #[test]
    fn arabic_prayer_labels_use_the_arabic_phrasing() {
        assert_eq!(
            prayer_countdown_ar("الفجر", 7 * 3600 + 39 * 60, false),
            "الفجر بعد 7h 39m"
        );
        assert_eq!(
            prayer_countdown_ar("الفجر", 59 * 60 + 12, true),
            "الفجر بعد 59m 12s"
        );
        assert_eq!(prayer_countdown_ar("الفجر", 45, true), "الفجر بعد 45s");
        assert_eq!(prayer_countdown_ar("الفجر", 0, true), "الفجر الآن");
        assert_eq!(prayer_countdown_ar("الفجر", 20, false), "الفجر الآن");
        assert_eq!(prayer_hud_ar("الفجر", 15), "الفجر بعد 15 دقيقة");
        assert_eq!(prayer_hud_ar("الفجر", 0), "حان وقت الفجر");
        assert_eq!(prayer_hud_ar("الفجر", 60), "الفجر بعد ساعة");
        assert_eq!(prayer_hud_ar("الفجر", 90), "الفجر بعد ساعة و 30 دقيقة");
        assert_eq!(prayer_hud_ar("الفجر", 120), "الفجر بعد 2 ساعات");
    }
}
