//! Optional frame profiler logging for Gallery.

#[cfg(feature = "profiler")]
use gpui::{App, Window};
#[cfg(feature = "profiler")]
use std::time::Instant;

#[cfg(feature = "profiler")]
pub fn init_profile(window: &mut Window) -> Option<Instant> {
    if std::env::var_os("VITRAL_PROFILE").is_some() {
        window.set_debug_frame_overlay_mode(gpui::DebugFrameOverlayMode::Full);
        Some(Instant::now() + std::time::Duration::from_secs(1))
    } else {
        None
    }
}

#[cfg(feature = "profiler")]
macro_rules! profile_summary {
    ($label:expr, $hist:expr) => {{
        let histogram = &$hist;
        if histogram.len() == 0 {
            String::new()
        } else {
            format!(
                "{} p50={:.2} p95={:.2} p99={:.2} max={:.2} mean={:.2} ",
                $label,
                histogram.value_at_quantile(0.5) as f64 / 1_000_000.,
                histogram.value_at_quantile(0.95) as f64 / 1_000_000.,
                histogram.value_at_quantile(0.99) as f64 / 1_000_000.,
                histogram.max() as f64 / 1_000_000.,
                histogram.mean() / 1_000_000.,
            )
        }
    }};
}

#[cfg(feature = "profiler")]
pub fn log_profile(profile_next: &mut Option<std::time::Instant>, window: &mut Window, cx: &App) {
    let Some(next) = *profile_next else {
        return;
    };
    let now = Instant::now();
    if now < next {
        return;
    }
    *profile_next = Some(now + std::time::Duration::from_secs(1));
    let frame = window.frame_duration_snapshot();
    let input = window.input_latency_snapshot();
    let refresh = window
        .refresh_interval(cx)
        .map(|duration| format!("{:.2}ms", duration.as_secs_f64() * 1000.))
        .unwrap_or_else(|| "unknown".into());
    let mut line = format!("REFRESH={refresh} ");
    line.push_str(&profile_summary!(
        "DIRTY_TO_PRESENT",
        frame.dirty_to_present_histogram
    ));
    line.push_str(&profile_summary!("DRAW", frame.draw_duration_histogram));
    line.push_str(&profile_summary!(
        "PRESENT_INTERVAL",
        frame.present_interval_histogram
    ));
    line.push_str(&profile_summary!("INPUT_LATENCY", input.latency_histogram));
    line.push_str(&format!(
        "MID_DRAW_DROPPED={} ",
        input.mid_draw_events_dropped
    ));
    for refresh_frames in &frame.by_refresh_interval {
        let refresh = refresh_frames
            .refresh_interval
            .map(|duration| format!("{:.2}ms", duration.as_secs_f64() * 1000.))
            .unwrap_or_else(|| "unknown".into());
        line.push_str(&format!(
            "| HZ={refresh} DRAWN={} ON_TIME={} LATE={} MISSED={} ",
            refresh_frames.frames_drawn,
            refresh_frames.frames_on_time,
            refresh_frames.frames_late,
            refresh_frames.missed_refreshes,
        ));
        line.push_str(&profile_summary!("WORK", refresh_frames.work));
        line.push_str(&profile_summary!("INPUT_WORK", refresh_frames.input_work));
    }
    let path =
        std::env::var("VITRAL_PROFILE_LOG").unwrap_or_else(|_| "gallery-profile.log".to_string());
    use std::io::Write as _;
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(file, "{line}");
    }
}
