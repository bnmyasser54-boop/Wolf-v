// Rustamic (Dynamic Rust) — Cairo, Egypt prayer times
// Copyright (C) 2026 AndrewNg (AndrewQng) <https://github.com/AndrewQng/DynamicRust>
// SPDX-License-Identifier: GPL-3.0-only

//! Offline prayer times for Cairo, Egypt.
//!
//! The five daily prayers are computed locally (no network) with the Egyptian General
//! Authority of Survey method — Fajr 19.5°, Isha 17.5°, standard Asr — and converted with
//! Egypt's Africa/Cairo clock: UTC+2, plus daylight saving time (UTC+3) from the last Friday
//! of April to the last Friday of October.

use std::time::{SystemTime, UNIX_EPOCH};

/// Cairo (Egypt) coordinates used for every calculation.
pub const CAIRO_LAT: f64 = 30.0444;
pub const CAIRO_LON: f64 = 31.2357;

const FAJR_ANGLE: f64 = 19.5;
const ISHA_ANGLE: f64 = 17.5;
const RISE_SET_ANGLE: f64 = 0.833;
const ASR_FACTOR: f64 = 1.0;

const DAY_SECS: i64 = 86_400;
const STD_OFFSET_SECS: i64 = 2 * 3_600;
const DST_OFFSET_SECS: i64 = 3 * 3_600;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prayer {
    Fajr,
    Sunrise,
    Dhuhr,
    Asr,
    Maghrib,
    Isha,
}

/// Every row shown in the prayer panel, in order.
pub const ALL: [Prayer; 6] = [
    Prayer::Fajr,
    Prayer::Sunrise,
    Prayer::Dhuhr,
    Prayer::Asr,
    Prayer::Maghrib,
    Prayer::Isha,
];

impl Prayer {
    pub fn index(self) -> usize {
        match self {
            Prayer::Fajr => 0,
            Prayer::Sunrise => 1,
            Prayer::Dhuhr => 2,
            Prayer::Asr => 3,
            Prayer::Maghrib => 4,
            Prayer::Isha => 5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Prayer::Fajr => "Fajr",
            Prayer::Sunrise => "Sunrise",
            Prayer::Dhuhr => "Dhuhr",
            Prayer::Asr => "Asr",
            Prayer::Maghrib => "Maghrib",
            Prayer::Isha => "Isha",
        }
    }

    pub fn name_ar(self) -> &'static str {
        match self {
            Prayer::Fajr => "الفجر",
            Prayer::Sunrise => "الشروق",
            Prayer::Dhuhr => "الظهر",
            Prayer::Asr => "العصر",
            Prayer::Maghrib => "المغرب",
            Prayer::Isha => "العشاء",
        }
    }

    /// Name in the chosen prayer-names language ("ar" → Arabic, anything else → English).
    pub fn display_name(self, names_lang: &str) -> &'static str {
        if names_lang.eq_ignore_ascii_case("ar") {
            self.name_ar()
        } else {
            self.name()
        }
    }

    /// Sunrise is listed for reference only: it has no prayer and never fires a reminder.
    pub fn is_prayer(self) -> bool {
        !matches!(self, Prayer::Sunrise)
    }
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Current UTC unix second, plus how many milliseconds are left until the next second starts
/// (1..=1000) — lets a live countdown wake exactly on each second boundary.
pub fn unix_second_and_remainder_ms() -> (i64, u64) {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    (ms.div_euclid(1_000), (1_000 - ms.rem_euclid(1_000)) as u64)
}

// ------------------------------------------------------------------ civil dates

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y } as i32, m, d)
}

fn is_leap_year(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(y) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// 0 = Sunday .. 6 = Saturday.
fn weekday_sun(y: i32, m: u32, d: u32) -> u32 {
    (days_from_civil(y, m, d) + 4).rem_euclid(7) as u32
}

fn last_weekday_of_month(y: i32, m: u32, weekday: u32) -> u32 {
    let last = days_in_month(y, m);
    last - (weekday_sun(y, m, last) + 7 - weekday) % 7
}

fn next_day(y: i32, m: u32, d: u32) -> (i32, u32, u32) {
    civil_from_days(days_from_civil(y, m, d) + 1)
}

// ------------------------------------------------------------------ Africa/Cairo clock

/// Egypt observes DST again since 2023: it starts at 00:00 on the last Friday of April and
/// ends at 24:00 on the last Thursday of October (i.e. 00:00 on the last Friday of October,
/// daylight time). Returns the UTC instants `[start, end)` for `year`.
fn dst_bounds(year: i32) -> (i64, i64) {
    let start = days_from_civil(year, 4, last_weekday_of_month(year, 4, 5)) * DAY_SECS
        - STD_OFFSET_SECS;
    let end = days_from_civil(year, 10, last_weekday_of_month(year, 10, 5)) * DAY_SECS
        - DST_OFFSET_SECS;
    (start, end)
}

/// UTC offset of Cairo at a given UTC unix instant.
pub fn cairo_offset_secs(unix: i64) -> i64 {
    let (y, _, _) = civil_from_days((unix + STD_OFFSET_SECS).div_euclid(DAY_SECS));
    let (start, end) = dst_bounds(y);
    if unix >= start && unix < end {
        DST_OFFSET_SECS
    } else {
        STD_OFFSET_SECS
    }
}

/// Civil date in Cairo at a given UTC unix instant.
pub fn cairo_date(unix: i64) -> (i32, u32, u32) {
    civil_from_days((unix + cairo_offset_secs(unix)).div_euclid(DAY_SECS))
}

/// Minutes after Cairo midnight of a unix instant (0..1440).
pub fn cairo_minute_of_day(unix: i64) -> u32 {
    let local = unix + cairo_offset_secs(unix);
    (local.rem_euclid(DAY_SECS) / 60) as u32
}

/// Unix instant of a Cairo wall-clock minute on a Cairo civil date.
fn unix_for_cairo_minute(y: i32, m: u32, d: u32, minute: u32) -> i64 {
    let day = days_from_civil(y, m, d);
    // The offset only changes at midnight, so the offset at (local - 2h) is the one in force.
    let probe = day * DAY_SECS + minute as i64 * 60 - STD_OFFSET_SECS;
    day * DAY_SECS + minute as i64 * 60 - cairo_offset_secs(probe)
}

// ------------------------------------------------------------------ astronomy

fn julian_date(y: i32, m: u32, d: u32) -> f64 {
    let (mut y, mut m) = (y, m);
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = (y as f64 / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y as f64 + 4716.0)).floor() + (30.6001 * (m as f64 + 1.0)).floor() + d as f64 + b
        - 1524.5
}

/// Sun declination (radians) and equation of time (hours) for a Julian day.
fn sun_position(jd: f64) -> (f64, f64) {
    let dd = jd - 2_451_545.0;
    let g = (357.529 + 0.985_600_28 * dd).rem_euclid(360.0).to_radians();
    let q = (280.459 + 0.985_647_36 * dd).rem_euclid(360.0);
    let l = (q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin())
        .rem_euclid(360.0)
        .to_radians();
    let e = (23.439 - 0.000_000_36 * dd).to_radians();
    let mut ra = (e.cos() * l.sin()).atan2(l.cos()).to_degrees() / 15.0;
    ra = ra.rem_euclid(24.0);
    let decl = (e.sin() * l.sin()).asin();
    let mut eqt = q / 15.0 - ra;
    if eqt > 12.0 {
        eqt -= 24.0;
    }
    if eqt < -12.0 {
        eqt += 24.0;
    }
    (decl, eqt)
}

/// Hours from noon for a sun depression angle (degrees below the horizon).
fn hour_angle(angle_deg: f64, lat: f64, decl: f64) -> f64 {
    let a = angle_deg.to_radians();
    let c = (-a.sin() - decl.sin() * lat.sin()) / (decl.cos() * lat.cos());
    c.clamp(-1.0, 1.0).acos().to_degrees() / 15.0
}

fn asr_depression_deg(factor: f64, lat: f64, decl: f64) -> f64 {
    -(1.0 / (factor + (lat - decl).abs().tan())).atan().to_degrees()
}

/// Local (Cairo) minutes after midnight for the six rows, for a given UTC offset.
fn compute_minutes(y: i32, m: u32, d: u32, tz_hours: f64) -> [u32; 6] {
    let jd = julian_date(y, m, d) - CAIRO_LON / (15.0 * 24.0);
    let (decl, eqt) = sun_position(jd);
    let lat = CAIRO_LAT.to_radians();
    let dhuhr = 12.0 + tz_hours - CAIRO_LON / 15.0 - eqt;
    let fajr = dhuhr - hour_angle(FAJR_ANGLE, lat, decl);
    let sunrise = dhuhr - hour_angle(RISE_SET_ANGLE, lat, decl);
    let asr = dhuhr + hour_angle(asr_depression_deg(ASR_FACTOR, lat, decl), lat, decl);
    let maghrib = dhuhr + hour_angle(RISE_SET_ANGLE, lat, decl);
    let isha = dhuhr + hour_angle(ISHA_ANGLE, lat, decl);
    let mut out = [0u32; 6];
    for (slot, hours) in out
        .iter_mut()
        .zip([fajr, sunrise, dhuhr, asr, maghrib, isha].iter())
    {
        *slot = (hours * 60.0).round().clamp(0.0, 1439.0) as u32;
    }
    out
}

/// Cairo prayer times for a Cairo civil date: minutes after local midnight.
pub fn times_for_date(y: i32, m: u32, d: u32) -> [u32; 6] {
    let noon = days_from_civil(y, m, d) * DAY_SECS + 12 * 3_600 - STD_OFFSET_SECS;
    let tz = cairo_offset_secs(noon) as f64 / 3_600.0;
    compute_minutes(y, m, d, tz)
}

/// The five prayers of a Cairo civil date as UTC unix instants (Sunrise included at index 1).
pub fn unix_times_for_date(y: i32, m: u32, d: u32) -> [i64; 6] {
    let mins = times_for_date(y, m, d);
    let mut out = [0i64; 6];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = unix_for_cairo_minute(y, m, d, mins[i]);
    }
    out
}

// ------------------------------------------------------------------ next prayer / reminders

/// The next prayer (never Sunrise) strictly after `now_unix`, with its UTC unix instant.
pub fn next_prayer(now_unix: i64) -> (Prayer, i64) {
    let (y, m, d) = cairo_date(now_unix);
    let times = unix_times_for_date(y, m, d);
    for prayer in ALL {
        if !prayer.is_prayer() {
            continue;
        }
        let at = times[prayer.index()];
        if at > now_unix {
            return (prayer, at);
        }
    }
    let (ny, nm, nd) = next_day(y, m, d);
    let tomorrow = unix_times_for_date(ny, nm, nd);
    (Prayer::Fajr, tomorrow[Prayer::Fajr.index()])
}

/// Every reminder that fires inside `(from_unix, to_unix]`, oldest first.
/// Each entry is `(prayer, minutes_before, fire_unix)`.
pub fn reminders_between(
    from_unix: i64,
    to_unix: i64,
    reminders: &[u32],
) -> Vec<(Prayer, u32, i64)> {
    let mut out: Vec<(Prayer, u32, i64)> = Vec::new();
    if to_unix <= from_unix || reminders.is_empty() {
        return out;
    }
    let max_lead = reminders.iter().copied().max().unwrap_or(0) as i64 * 60;
    // Start one day early so a reminder for a prayer just after `from_unix` is never missed.
    let (sy, sm, sd) = cairo_date(from_unix - DAY_SECS - max_lead);
    let mut date = (sy, sm, sd);
    for _ in 0..5 {
        let (y, m, d) = date;
        let times = unix_times_for_date(y, m, d);
        for prayer in ALL {
            if !prayer.is_prayer() {
                continue;
            }
            let at = times[prayer.index()];
            for &lead in reminders {
                let fire = at - lead as i64 * 60;
                if fire > from_unix && fire <= to_unix {
                    out.push((prayer, lead, fire));
                }
            }
        }
        date = next_day(y, m, d);
    }
    out.sort_by_key(|r| r.2);
    out
}

/// The soonest reminder strictly after `now_unix`, if any.
pub fn next_reminder(now_unix: i64, reminders: &[u32]) -> Option<(Prayer, u32, i64)> {
    if reminders.is_empty() {
        return None;
    }
    // Two days always cover the gap between consecutive prayers.
    reminders_between(now_unix, now_unix + 2 * DAY_SECS, reminders)
        .into_iter()
        .next()
}

// ------------------------------------------------------------------ labels

/// "17:06" (24h) or "5:06 PM".
pub fn format_hm(minute_of_day: u32, is_24h: bool) -> String {
    let m = minute_of_day % 1_440;
    let (h, mm) = (m / 60, m % 60);
    if is_24h {
        format!("{h:02}:{mm:02}")
    } else {
        let suffix = if h < 12 { "AM" } else { "PM" };
        let h12 = match h % 12 {
            0 => 12,
            x => x,
        };
        format!("{h12}:{mm:02} {suffix}")
    }
}

/// "07:56:38" for a positive duration in seconds (live countdown on the Prayer page).
pub fn format_hms(secs: i64) -> String {
    let s = secs.max(0);
    format!("{:02}:{:02}:{:02}", s / 3_600, (s % 3_600) / 60, s % 60)
}

/// Compact-pill countdown that drops the seconds while the prayer is an hour or more away:
/// "7h 39m" (>= 1 hour) → "59m 12s" (< 1 hour) → "45s" (< 1 minute).
pub fn format_countdown_seconds(secs: i64) -> String {
    let s = secs.max(0);
    let (h, m, sec) = (s / 3_600, (s % 3_600) / 60, s % 60);
    if h > 0 {
        format!("{h}h {m:02}m")
    } else if m > 0 {
        format!("{m}m {sec:02}s")
    } else {
        format!("{sec}s")
    }
}

/// "45m" or "1h 24m" for a positive duration in seconds.
pub fn format_countdown(secs: i64) -> String {
    let mins = (secs.max(0) + 30) / 60;
    if mins < 60 {
        format!("{mins}m")
    } else {
        format!("{}h {:02}m", mins / 60, mins % 60)
    }
}

/// "15 min" / "1h 30m" / "At prayer time" (lead = 0).
pub fn format_lead(minutes: u32) -> String {
    if minutes == 0 {
        "At prayer time".to_string()
    } else if minutes < 60 {
        format!("{minutes} min")
    } else {
        format!("{}h {:02}m", minutes / 60, minutes % 60)
    }
}

/// Compact offset for a settings pill: "30m", "1h", "1h 30m", "At time".
pub fn format_lead_short(minutes: u32) -> String {
    if minutes == 0 {
        "At time".to_string()
    } else if minutes < 60 {
        format!("{minutes}m")
    } else if minutes % 60 == 0 {
        format!("{}h", minutes / 60)
    } else {
        format!("{}h {:02}m", minutes / 60, minutes % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cairo_unix(y: i32, m: u32, d: u32, hh: u32, mm: u32) -> i64 {
        let day = days_from_civil(y, m, d);
        let probe = day * DAY_SECS + (hh * 60 + mm) as i64 * 60 - STD_OFFSET_SECS;
        day * DAY_SECS + (hh * 60 + mm) as i64 * 60 - cairo_offset_secs(probe)
    }

    /// Reference: Aladhan API, Egyptian General Authority of Survey (method 5), Cairo
    /// 30.0444N 31.2357E. Published times are rounded by the service, so allow ±2 minutes.
    fn assert_close(date: (i32, u32, u32), expected: [&str; 6]) {
        let got = times_for_date(date.0, date.1, date.2);
        for (i, want) in expected.iter().enumerate() {
            let parts: Vec<u32> = want.split(':').map(|p| p.parse().unwrap()).collect();
            let want_min = parts[0] * 60 + parts[1];
            let diff = got[i] as i32 - want_min as i32;
            assert!(
                diff.abs() <= 2,
                "{:?} row {i}: got {:02}:{:02}, want {want}",
                date,
                got[i] / 60,
                got[i] % 60
            );
        }
    }

    #[test]
    fn cairo_times_match_the_egyptian_authority_reference() {
        // Winter (UTC+2)
        assert_close((2026, 12, 26), ["05:16", "06:49", "11:56", "14:44", "17:02", "18:25"]);
        assert_close((2026, 1, 15), ["05:21", "06:52", "12:04", "14:57", "17:17", "18:38"]);
        // Summer (UTC+3, DST)
        assert_close((2026, 7, 15), ["04:21", "06:04", "13:01", "16:38", "19:58", "21:29"]);
        // First DST day (last Friday of April) and first standard day after DST ends.
        assert_close((2026, 4, 24), ["04:46", "06:19", "12:53", "16:29", "19:28", "20:51"]);
        assert_close((2026, 10, 30), ["04:40", "06:07", "11:39", "14:47", "17:10", "18:28"]);
    }

    #[test]
    fn egypt_dst_starts_last_friday_of_april_and_ends_last_thursday_of_october() {
        let (start, end) = dst_bounds(2026);
        // 2026-04-24 is the last Friday of April: 00:00 standard time jumps to 01:00 (UTC+3).
        assert_eq!(cairo_date(start), (2026, 4, 24));
        assert_eq!(cairo_minute_of_day(start), 60);
        assert_eq!(cairo_offset_secs(start - 1), STD_OFFSET_SECS);
        assert_eq!(cairo_offset_secs(start), DST_OFFSET_SECS);
        // 2026-10-29 is the last Thursday of October: 24:00 daylight time falls back to 23:00.
        assert_eq!(cairo_date(end - 1), (2026, 10, 29));
        assert_eq!(cairo_minute_of_day(end - 1), 23 * 60 + 59);
        assert_eq!(cairo_date(end), (2026, 10, 29));
        assert_eq!(cairo_minute_of_day(end), 23 * 60);
        assert_eq!(cairo_offset_secs(end - 1), DST_OFFSET_SECS);
        assert_eq!(cairo_offset_secs(end), STD_OFFSET_SECS);
    }

    #[test]
    fn next_prayer_skips_sunrise_and_rolls_to_tomorrow() {
        let (p, at) = next_prayer(cairo_unix(2026, 12, 26, 0, 30));
        assert_eq!(p, Prayer::Fajr);
        assert_eq!(cairo_date(at), (2026, 12, 26));
        assert_eq!(cairo_minute_of_day(at), times_for_date(2026, 12, 26)[0]);

        // Between sunrise and Dhuhr the next prayer is Dhuhr, never Sunrise.
        let (p, at) = next_prayer(cairo_unix(2026, 12, 26, 8, 0));
        assert_eq!(p, Prayer::Dhuhr);
        assert_eq!(cairo_date(at), (2026, 12, 26));

        // After Isha the next prayer is tomorrow's Fajr.
        let (p, at) = next_prayer(cairo_unix(2026, 12, 26, 22, 0));
        assert_eq!(p, Prayer::Fajr);
        assert_eq!(cairo_date(at), (2026, 12, 27));
    }

    #[test]
    fn reminders_fire_before_each_prayer_once_per_offset() {
        let fajr = unix_times_for_date(2026, 12, 26)[0];
        let leads = [30u32, 15, 0];
        // Window just before Fajr: all three reminders must be due, oldest first.
        let got = reminders_between(fajr - 31 * 60, fajr, &leads);
        assert_eq!(got.len(), 3);
        assert_eq!(got[0].1, 30);
        assert_eq!(got[1].1, 15);
        assert_eq!(got[2].1, 0);
        assert!(got.iter().all(|r| r.0 == Prayer::Fajr));
        assert_eq!(got[2].2, fajr);

        // Nothing is due in a quiet window, and no reminder ever repeats.
        assert!(reminders_between(fajr + 1, fajr + 300, &leads).is_empty());

        // The soonest reminder from just after Fajr is for the next prayer.
        let next = next_reminder(fajr + 1, &leads).expect("a reminder follows");
        assert_eq!(next.0, Prayer::Dhuhr);
        assert!(next.2 > fajr);
    }

    #[test]
    fn sunrise_never_gets_a_reminder() {
        let t = unix_times_for_date(2026, 12, 26);
        let sunrise = t[Prayer::Sunrise.index()];
        let due = reminders_between(sunrise - 3600, sunrise, &[15]);
        assert!(due.iter().all(|r| r.0 != Prayer::Sunrise));
    }

    #[test]
    fn prayer_names_switch_between_english_and_arabic() {
        assert_eq!(Prayer::Fajr.display_name("en"), "Fajr");
        assert_eq!(Prayer::Fajr.display_name("ar"), "الفجر");
        assert_eq!(Prayer::Sunrise.display_name("ar"), "الشروق");
        assert_eq!(Prayer::Dhuhr.display_name("ar"), "الظهر");
        assert_eq!(Prayer::Asr.display_name("ar"), "العصر");
        assert_eq!(Prayer::Maghrib.display_name("ar"), "المغرب");
        assert_eq!(Prayer::Isha.display_name("ar"), "العشاء");
        // Anything unknown falls back to English.
        assert_eq!(Prayer::Isha.display_name("vi"), "Isha");
    }

    #[test]
    fn labels_format_24h_12h_and_countdowns() {
        assert_eq!(format_hm(17 * 60 + 6, true), "17:06");
        assert_eq!(format_hm(17 * 60 + 6, false), "5:06 PM");
        assert_eq!(format_hm(0, false), "12:00 AM");
        assert_eq!(format_hm(12 * 60, false), "12:00 PM");
        assert_eq!(format_countdown(45 * 60), "45m");
        assert_eq!(format_countdown(84 * 60), "1h 24m");
        assert_eq!(format_hms(7 * 3600 + 56 * 60 + 38), "07:56:38");
        assert_eq!(format_hms(0), "00:00:00");
        assert_eq!(format_hms(-5), "00:00:00");
        // Hours away: no seconds. Under an hour: minutes + seconds. Last minute: seconds only.
        assert_eq!(format_countdown_seconds(7 * 3600 + 39 * 60 + 12), "7h 39m");
        assert_eq!(format_countdown_seconds(3600), "1h 00m");
        assert_eq!(format_countdown_seconds(3599), "59m 59s");
        assert_eq!(format_countdown_seconds(39 * 60 + 5), "39m 05s");
        assert_eq!(format_countdown_seconds(42), "42s");
        assert_eq!(format_countdown_seconds(0), "0s");
        assert_eq!(format_countdown_seconds(-9), "0s");
        assert_eq!(format_lead(0), "At prayer time");
        assert_eq!(format_lead(15), "15 min");
        assert_eq!(format_lead(90), "1h 30m");
        assert_eq!(format_lead_short(0), "At time");
        assert_eq!(format_lead_short(15), "15m");
        assert_eq!(format_lead_short(60), "1h");
        assert_eq!(format_lead_short(90), "1h 30m");
    }
}
