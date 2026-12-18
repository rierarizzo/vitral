//! Pure Blanket domain: sounds, playback state and page identity.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlanketPage {
    Sounds,
    Settings,
}

#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub title: &'static str,
    pub icon: &'static str,
    pub volume: f32,
    pub enabled: bool,
}

pub const SOUNDS: [(&str, &str, f32, bool); 14] = [
    ("Birds", "icons/birds.svg", 1.0, false),
    ("Boat", "icons/boat.svg", 0.51, false),
    ("City", "icons/city.svg", 0.50, false),
    ("Coffee Shop", "icons/coffee-shop.svg", 1.0, false),
    ("Fireplace", "icons/fireplace.svg", 0.50, true),
    ("Pink Noise", "icons/pink-noise.svg", 0.50, false),
    ("Rain", "icons/rain.svg", 0.50, false),
    ("Summer Night", "icons/summer-night.svg", 0.50, false),
    ("Storm", "icons/storm.svg", 0.50, true),
    ("Stream", "icons/stream.svg", 0.50, false),
    ("Train", "icons/train.svg", 0.50, false),
    ("Waves", "icons/waves.svg", 0.50, false),
    ("White Noise", "icons/white-noise.svg", 0.50, false),
    ("Wind", "icons/wind.svg", 0.50, false),
];

pub fn volume_percent(volume: f32) -> i32 {
    (volume.clamp(0., 1.) * 100.).round() as i32
}

pub fn active_sound(sounds: &[Sound]) -> bool {
    sounds.iter().any(|sound| sound.enabled)
}
