// [LCT-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Loading,
    Playing,
    Paused,
    Ended,
    Failed(u32),
}

pub struct Track {
    pub id: i32,
    pub name: String,
    pub on: bool,
}

#[derive(Default)]
pub struct Tracks {
    pub sound: Vec<Track>,
    pub words: Vec<Track>,
}

// [LCT-02]
pub trait Engine {
    fn state(&self) -> State;
    fn play(&self, on: bool);
    fn time(&self) -> f64;
    fn length(&self) -> f64;
    fn seek(&self, s: f64);
    fn volume(&self, v: f32, mute: bool);
    fn rate(&self, r: f64);
    fn size(&self) -> Option<(u32, u32)>;
    fn shape(&self) -> Option<(f64, f64)>;
    fn fit(&self);
    fn tracks(&self) -> Tracks;
    fn sound(&self, id: i32);
    fn words(&self, id: i32);
    fn facts(&self) -> Vec<(&'static str, String)>;
}
