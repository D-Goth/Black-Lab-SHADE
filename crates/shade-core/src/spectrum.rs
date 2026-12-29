use std::f32::consts::PI;

pub const FFT: usize = 2048;

// [SPC-01]
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    pub bands: usize,
    pub min_hz: f32,
    pub max_hz: f32,
    pub attack_ms: f32,
    pub decay_ms: f32,
    pub sensitivity_db: f32,
}

// [SPC-02]
pub const BULLSEYE: Tuning = Tuning { bands: 7, min_hz: 20.0, max_hz: 20_000.0, attack_ms: 10.0, decay_ms: 250.0, sensitivity_db: 60.0 };
pub const VOX_FAST: Tuning = Tuning { bands: 6, min_hz: 20.0, max_hz: 12_000.0, attack_ms: 5.0, decay_ms: 50.0, sensitivity_db: 50.0 };
pub const VOX_SLOW: Tuning = Tuning { bands: 6, min_hz: 20.0, max_hz: 20_000.0, attack_ms: 8.0, decay_ms: 150.0, sensitivity_db: 50.0 };
pub const VOX: Tuning = Tuning { bands: 4, min_hz: 80.0, max_hz: 20_000.0, attack_ms: 15.0, decay_ms: 75.0, sensitivity_db: 45.0 };

// [SPC-03]
pub struct Analyzer {
    ring: Vec<f32>,
    head: usize,
    window: Vec<f32>,
    power: Vec<f32>,
}

impl Default for Analyzer {
    fn default() -> Self {
        Self {
            ring: vec![0.0; FFT],
            head: 0,
            window: (0..FFT).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / (FFT - 1) as f32).cos()).collect(),
            power: vec![0.0; FFT / 2],
        }
    }
}

impl Analyzer {
    pub fn push(&mut self, samples: impl Iterator<Item = f32>) {
        for s in samples {
            self.ring[self.head] = if s.is_finite() { s } else { 0.0 };
            self.head = (self.head + 1) % FFT;
        }
    }

    // [SPC-04]
    pub fn analyze(&mut self) {
        let mut re: Vec<f32> = (0..FFT).map(|i| self.ring[(self.head + i) % FFT] * self.window[i]).collect();
        let mut im = vec![0.0; FFT];
        fft(&mut re, &mut im);
        let k = 4.0 / FFT as f32;
        for (i, p) in self.power.iter_mut().enumerate() {
            *p = ((re[i] * k).powi(2) + (im[i] * k).powi(2)).min(1.0);
        }
    }

    // [SPC-05]
    pub fn bands(&self, t: &Tuning, rate: f32) -> [f32; 7] {
        let mut out = [0.0; 7];
        let ratio = t.max_hz / t.min_hz;
        for (i, o) in out.iter_mut().enumerate().take(t.bands) {
            let edge = |n: usize| t.min_hz * ratio.powf(n as f32 / t.bands as f32) * FFT as f32 / rate;
            let a = (edge(i) as usize).clamp(1, FFT / 2 - 1);
            let b = (edge(i + 1).ceil() as usize).clamp(a + 1, FFT / 2);
            let peak = self.power[a..b].iter().cloned().fold(0.0, f32::max);
            *o = (10.0 / t.sensitivity_db * peak.max(1e-10).log10() + 1.0).clamp(0.0, 1.0);
        }
        out
    }
}

// [SPC-06]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Levels(pub [f32; 7]);

impl Levels {
    pub fn follow(&mut self, target: [f32; 7], t: &Tuning, dt_ms: f32) {
        for (l, v) in self.0.iter_mut().zip(target) {
            let ms = if v > *l { t.attack_ms } else { t.decay_ms };
            let keep = 0.01f32.powf(dt_ms / ms.max(1.0));
            *l = v + (*l - v) * keep;
            if *l < 0.002 {
                *l = 0.0;
            }
        }
    }

    pub fn silent(&self) -> bool {
        self.0.iter().all(|v| *v == 0.0)
    }
}

// [SPC-07]
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let a = -2.0 * PI / len as f32;
        for k in 0..len / 2 {
            let (s, c) = (a * k as f32).sin_cos();
            for i in (k..n).step_by(len) {
                let q = i + len / 2;
                let (x, y) = (re[q] * c - im[q] * s, re[q] * s + im[q] * c);
                (re[q], im[q]) = (re[i] - x, im[i] - y);
                re[i] += x;
                im[i] += y;
            }
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32) -> Analyzer {
        let mut a = Analyzer::default();
        a.push((0..FFT * 2).map(|i| (2.0 * PI * hz * i as f32 / 48_000.0).sin()));
        a.analyze();
        a
    }

    #[test]
    fn une_note_allume_sa_bande() {
        for (hz, band) in [(60.0, 1), (1000.0, 3), (12_000.0, 6)] {
            let b = tone(hz).bands(&BULLSEYE, 48_000.0);
            let best = (0..7).max_by(|x, y| b[*x].total_cmp(&b[*y])).unwrap();
            assert!(best == band || b[band] > 0.95, "{hz} Hz : {b:?}");
            assert!(b[band] > 0.9);
        }
    }

    #[test]
    fn silence_retombe() {
        let mut l = Levels([1.0; 7]);
        for _ in 0..40 {
            l.follow([0.0; 7], &VOX_FAST, 33.0);
        }
        assert!(l.silent());
        let mut a = Analyzer::default();
        a.push([f32::NAN; 10].into_iter());
        a.analyze();
        assert_eq!(a.bands(&BULLSEYE, 48_000.0), [0.0; 7]);
    }
}
