//! Spectrum analysis for the pages: a Hann-windowed FFT of the newest samples, read out on
//! log-spaced bands with fractional-octave smoothing and a falling decay.

#![allow(dead_code)] // the pages' toolbox: not every page uses every piece

use std::f32::consts::PI;

/// The twiddle factors of an `n`-point FFT as (sin, cos) of `-2π k / len`: the factor for `k` in
/// the stage of length `len` is entry `len / 2 - 1 + k`. Built once per size, not per butterfly.
pub fn twiddles(n: usize) -> Vec<(f32, f32)> {
    let mut t = Vec::with_capacity(n.saturating_sub(1));
    let mut len = 2;
    while len <= n {
        let step = -2.0 * PI / len as f32;
        t.extend((0..len / 2).map(|k| (step * k as f32).sin_cos()));
        len <<= 1;
    }
    t
}

/// In-place radix-2 FFT of `re` + i`im` (length a power of two), with `twiddles(re.len())`.
pub fn fft(re: &mut [f32], im: &mut [f32], twiddle: &[(f32, f32)]) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && im.len() == n && twiddle.len() + 1 == n.max(1));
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
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = twiddle[len / 2 - 1 + k];
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// A spectrum on `bands` log-spaced frequencies from `lo` to `hi` Hz, in dB (a sine at full
/// scale reads about 0 dB), smoothed over `1/smooth` octave and falling at `decay_db_s`.
pub struct Spectrum {
    pub lo: f32,
    pub hi: f32,
    /// Band levels in dB, low to high.
    pub db: Vec<f32>,
    window: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
    twiddle: Vec<(f32, f32)>,
    smooth: f32,
    decay_db_s: f32,
}

pub const SPECTRUM_FLOOR: f32 = -120.0;

impl Spectrum {
    pub fn new(size: usize, bands: usize, lo: f32, hi: f32) -> Self {
        let size = size.next_power_of_two();
        let window = (0..size).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / size as f32).cos()).collect();
        let twiddle = twiddles(size);
        Self { lo, hi, db: vec![SPECTRUM_FLOOR; bands], window, re: vec![0.0; size], im: vec![0.0; size], twiddle, smooth: 6.0, decay_db_s: 40.0 }
    }

    /// No peak hold: every update reads the newest window as it is (for comparing two spectra).
    pub fn instant(mut self) -> Self {
        self.decay_db_s = f32::INFINITY;
        self
    }

    /// The frequency of band `i`.
    pub fn freq(&self, i: usize) -> f32 {
        let n = self.db.len().max(2) - 1;
        self.lo * (self.hi / self.lo).powf(i as f32 / n as f32)
    }

    /// Takes the newest samples and updates the bands: at each frequency the louder of the two channels, so
    /// what only one of them or only the stereo sides carry shows too.
    pub fn update(&mut self, left: &[f32], right: Option<&[f32]>, sample_rate: f32, dt: f32) {
        let size = self.re.len();
        let take = left.len().min(size);
        let off = left.len() - take;
        // Two real signals in one FFT: left as its real part, right as its imaginary part.
        for i in 0..size {
            let (l, r) = if i < size - take {
                (0.0, 0.0)
            } else {
                let j = off + i - (size - take);
                (left[j], right.and_then(|r| r.get(j)).copied().unwrap_or(0.0))
            };
            (self.re[i], self.im[i]) = (l * self.window[i], r * self.window[i]);
        }
        fft(&mut self.re, &mut self.im, &self.twiddle);
        // Power per bin, scaled so a full-scale sine reads 0 dB (Hann has gain 0.5). With a = X[k] and
        // b = X[size - k] the left channel has |a + conj b|^2 / 4 and the right one |a - conj b|^2 / 4.
        let norm = 4.0 / (size as f32 * size as f32);
        let half = size / 2;
        let bin_hz = sample_rate / size as f32;
        let fall = self.decay_db_s * dt.max(0.0);
        for b in 0..self.db.len() {
            let f = self.freq(b);
            let width = 2f32.powf(0.5 / self.smooth);
            let (lo, hi) = (((f / width) / bin_hz).floor() as usize, ((f * width) / bin_hz).ceil() as usize);
            let (lo, hi) = (lo.clamp(1, half - 1), hi.clamp(1, half - 1));
            let mut p = 0.0f32;
            for k in lo..=hi.max(lo) {
                let (a, b) = ((self.re[k], self.im[k]), (self.re[size - k], self.im[size - k]));
                p = p.max(a.0 * a.0 + a.1 * a.1 + b.0 * b.0 + b.1 * b.1 + 2.0 * (a.0 * b.0 - a.1 * b.1).abs());
            }
            let level = (10.0 * (p * norm).max(1e-14).log10()).max(SPECTRUM_FLOOR);
            let old = self.db[b];
            self.db[b] = if level >= old { level } else { (old - fall).max(level) };
        }
    }

    pub fn clear(&mut self) {
        self.db.fill(SPECTRUM_FLOOR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_scale_sine_reads_near_zero_at_its_frequency() {
        let sr = 48_000.0;
        let x: Vec<f32> = (0..4096).map(|i| (2.0 * PI * 1000.0 * i as f32 / sr).sin()).collect();
        let mut s = Spectrum::new(4096, 120, 20.0, 20_000.0);
        s.update(&x, None, sr, 0.0);
        let (i, peak) = s.db.iter().enumerate().fold((0, f32::MIN), |m, (i, &v)| if v > m.1 { (i, v) } else { m });
        assert!((s.freq(i) / 1000.0 - 1.0).abs() < 0.1, "peak at {} Hz", s.freq(i));
        assert!(peak > -2.0 && peak < 1.0, "peak {peak} dB");
        let far = s.db[s.db.len() - 5];
        assert!(far < -60.0, "far band {far}");
    }

    /// Sound in one channel only, or only in the stereo sides (opposite signals), reads like the same sound in both.
    #[test]
    fn one_channel_and_the_sides_read_like_both() {
        let sr = 48_000.0;
        let tone = |hz: f32, gain: f32| -> Vec<f32> { (0..4096).map(|i| gain * (2.0 * PI * hz * i as f32 / sr).sin()).collect() };
        let read = |l: &[f32], r: &[f32], hz: f32| {
            let mut s = Spectrum::new(4096, 120, 20.0, 20_000.0);
            s.update(l, Some(r), sr, 0.0);
            (0..120).filter(|&i| (s.freq(i) / hz - 1.0).abs() < 0.1).map(|i| s.db[i]).fold(SPECTRUM_FLOOR, f32::max)
        };
        let (x, minus, none, other) = (tone(1000.0, 0.5), tone(1000.0, -0.5), vec![0.0; 4096], tone(5000.0, 0.05));
        let both = read(&x, &x, 1000.0);
        assert!((both + 6.0).abs() < 1.0, "both: {both} dB");
        for (what, l, r) in [("left", &x, &none), ("right", &none, &x), ("sides", &x, &minus), ("another tone right", &x, &other)] {
            let level = read(l, r, 1000.0);
            assert!((level - both).abs() < 0.01, "{what}: {level} dB, both: {both} dB");
        }
        let quiet = read(&x, &other, 5000.0);
        assert!((quiet - both + 20.0).abs() < 0.1, "5 kHz, 20 dB softer, on the right only: {quiet} dB");
    }

    /// The pre-change FFT, with `sin_cos` inside each butterfly: the reference for the cached one.
    fn fft_per_butterfly(re: &mut [f32], im: &mut [f32]) {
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
            let step = -2.0 * PI / len as f32;
            for start in (0..n).step_by(len) {
                for k in 0..len / 2 {
                    let (s, c) = (step * k as f32).sin_cos();
                    let (a, b) = (start + k, start + k + len / 2);
                    let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            len <<= 1;
        }
    }

    /// The cached factors give the same spectrum bit for bit, so the pictures do not change.
    /// (Comparing table entries with a copied loop does not work: the same `sin_cos` can compile
    /// to different bits at two call sites.)
    #[test]
    fn cached_twiddles_give_the_same_fft_bit_for_bit() {
        let mut seed = 12345u32;
        for n in [4096usize, 8192] {
            let mut rnd = || {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 8) as f32 / 16777216.0 - 0.5
            };
            let (re0, im0): (Vec<f32>, Vec<f32>) = (0..n).map(|_| (rnd(), rnd())).unzip();
            let (mut a_re, mut a_im) = (re0.clone(), im0.clone());
            fft_per_butterfly(&mut a_re, &mut a_im);
            let (mut b_re, mut b_im) = (re0, im0);
            fft(&mut b_re, &mut b_im, &twiddles(n));
            let same = |x: &[f32], y: &[f32]| x.iter().zip(y).all(|(a, b)| a.to_bits() == b.to_bits());
            assert!(same(&a_re, &b_re) && same(&a_im, &b_im), "n {n}");
        }
    }

    /// One `update` at the sizes the pages use: the lane (4096 samples, 24 bands) and the 3D
    /// terrain (8192, 96 bands). Least and median of 200 updates, wall time.
    /// `cargo test --release --lib update_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn update_cost() {
        let sr = 48_000.0;
        for (size, bands) in [(4096, 24), (8192, 96)] {
            let x: Vec<f32> = (0..size).map(|i| (2.0 * PI * 1000.0 * i as f32 / sr).sin()).collect();
            let mut s = Spectrum::new(size, bands, 20.0, 20_000.0).instant();
            for _ in 0..20 {
                s.update(&x, Some(&x), sr, 1.0 / 30.0);
            }
            let mut ms: Vec<f64> = (0..200)
                .map(|_| {
                    let t0 = std::time::Instant::now();
                    s.update(&x, Some(&x), sr, 1.0 / 30.0);
                    t0.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            ms.sort_by(f64::total_cmp);
            println!("size {size} bands {bands}: update least {:.3} ms, median {:.3} ms", ms[0], ms[ms.len() / 2]);
        }
    }
}
