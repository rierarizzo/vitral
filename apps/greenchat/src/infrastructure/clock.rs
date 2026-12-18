//! Platform local clock for demo timestamps.

/// Minutes since 1970-01-01 00:00 in local time.
pub fn now_minutes() -> i64 {
    let (y, m, d, h, min) = local_now();
    crate::domain::time::days_from_civil(y, m, d) * 1440 + h as i64 * 60 + min as i64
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
