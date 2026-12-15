//! Local-time helpers for sample timestamps and Spanish labels.

/// Minutes since 1970-01-01 00:00 in local time.
pub fn now_minutes() -> i64 {
    let (y, m, d, h, min) = local_now();
    days_from_civil(y, m, d) * 1440 + h as i64 * 60 + min as i64
}

/// Local date and time components of `now_minutes()`.
pub fn today_start_minutes(now: i64) -> i64 {
    now - now.rem_euclid(1440)
}

pub fn clock(minutes: i64) -> String {
    let (_, _, _, h, m) = split(minutes);
    format!("{h:02}:{m:02}")
}

pub fn list_time(timestamp: i64, now: i64) -> String {
    let (ty, _, _, h, m) = split(timestamp);
    let (ny, _, _, _, _) = split(now);
    let t_day = timestamp.div_euclid(1440);
    let n_day = now.div_euclid(1440);
    if t_day == n_day {
        return format!("{h:02}:{m:02}");
    }
    if t_day == n_day - 1 {
        return "Ayer".to_string();
    }
    let diff = n_day - t_day;
    if diff > 1 && diff < 7 {
        return weekday_short(t_day).to_string();
    }
    let (_, tm, td, _, _) = split(timestamp);
    if ty == ny {
        format!("{td} {}", month_short(tm))
    } else {
        format!("{td} {} {:02}", month_short(tm), ty % 100)
    }
}

pub fn date_divider(timestamp: i64, now: i64) -> String {
    let t_day = timestamp.div_euclid(1440);
    let n_day = now.div_euclid(1440);
    if t_day == n_day {
        return "Hoy".to_string();
    }
    if t_day == n_day - 1 {
        return "Ayer".to_string();
    }
    let (ty, tm, td, _, _) = split(timestamp);
    let (ny, _, _, _, _) = split(now);
    let base = format!("{}, {} de {}", weekday_full(t_day), td, month_full(tm));
    let text = if ty == ny {
        base
    } else {
        format!("{base} de {ty}")
    };
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => text,
    }
}

/// Folds Spanish accents and case so search ignores them.
pub fn normalize_for_search(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.trim().chars().flat_map(|ch| ch.to_lowercase()) {
        if let Some(plain) = strip_accent(ch) {
            out.push(plain);
        }
    }
    out
}

pub fn first_name(full_name: &str) -> &str {
    full_name
        .split_whitespace()
        .next()
        .unwrap_or(full_name.trim())
}

fn strip_accent(ch: char) -> Option<char> {
    let plain = match ch {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        'ý' | 'ÿ' => 'y',
        '\u{0301}' | '\u{0308}' | '\u{0302}' | '\u{0303}' | '\u{0300}' | '\u{030A}'
        | '\u{0327}' => {
            return None;
        }
        other => other,
    };
    Some(plain)
}

fn split(minutes: i64) -> (i32, u32, u32, u32, u32) {
    let day = minutes.div_euclid(1440);
    let rem = minutes.rem_euclid(1440);
    let (y, m, d) = civil_from_days(day);
    (y, m, d, (rem / 60) as u32, (rem % 60) as u32)
}

fn weekday(t_day: i64) -> usize {
    (t_day + 3).rem_euclid(7) as usize
}

fn weekday_short(t_day: i64) -> &'static str {
    const NAMES: [&str; 7] = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];
    NAMES[weekday(t_day)]
}

fn weekday_full(t_day: i64) -> &'static str {
    const NAMES: [&str; 7] = [
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
        "domingo",
    ];
    NAMES[weekday(t_day)]
}

fn month_short(month: u32) -> &'static str {
    const NAMES: [&str; 12] = [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
    ];
    NAMES[(month.saturating_sub(1) as usize).min(11)]
}

fn month_full(month: u32) -> &'static str {
    const NAMES: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    NAMES[(month.saturating_sub(1) as usize).min(11)]
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

#[cfg(windows)]
fn local_now() -> (i32, u32, u32, u32, u32) {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
    let mut st = SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    // SAFETY: GetLocalTime fills the SYSTEMTIME struct we own.
    unsafe { GetLocalTime(&mut st) };
    (
        st.year as i32,
        st.month as u32,
        st.day as u32,
        st.hour as u32,
        st.minute as u32,
    )
}

#[cfg(not(windows))]
fn local_now() -> (i32, u32, u32, u32, u32) {
    use std::time::{SystemTime, UNIX_EPOCH};
    let minutes = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64 / 60)
        .unwrap_or(0);
    split(minutes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> i64 {
        days_from_civil(y, m, d) * 1440 + h as i64 * 60 + min as i64
    }

    #[test]
    fn round_trips_civil_dates() {
        assert_eq!(
            civil_from_days(days_from_civil(2026, 12, 14)),
            (2026, 12, 14)
        );
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(weekday(days_from_civil(1970, 1, 1)), 3);
    }

    #[test]
    fn formats_spanish_list_and_divider_labels() {
        let now = at(2026, 12, 14, 18, 55);
        assert_eq!(list_time(at(2026, 12, 14, 9, 5), now), "09:05");
        assert_eq!(list_time(at(2026, 12, 13, 20, 0), now), "Ayer");
        assert_eq!(list_time(at(2026, 12, 11, 12, 0), now), "Vie");
        assert_eq!(list_time(at(2026, 11, 2, 12, 0), now), "2 nov");
        assert_eq!(date_divider(at(2026, 12, 14, 1, 0), now), "Hoy");
        assert_eq!(date_divider(at(2026, 12, 13, 1, 0), now), "Ayer");
        assert_eq!(
            date_divider(at(2026, 12, 8, 1, 0), now),
            "Martes, 8 de diciembre"
        );
    }

    #[test]
    fn search_ignores_accents_and_case() {
        assert_eq!(normalize_for_search("  Diseño · Sofía  "), "diseno · sofia");
        assert_eq!(first_name("Tomás Vega"), "Tomás");
    }
}
