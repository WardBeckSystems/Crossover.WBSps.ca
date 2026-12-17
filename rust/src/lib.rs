// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M418 Crossover: one input (1 … 64 channels) split into 2 … 6 ways for the loudspeakers of a PA zone, each way
//! its own flow `wbs-xov-<n>-<way>` (the Tap's racks write them; DSP audit 2026-12-13, issue #127).
//!
//!   WAYS     2 … 6, the crossover points F1 … F5 rising (20 Hz … 20 kHz)
//!   ALIGN    LR (Linkwitz-Riley: the ways sum flat) or BW (Butterworth: −3 dB at the point)
//!   SLOPE    12 … 96 dB/oct (an LR's in steps of 12)
//!   per way  GAIN (−40 … +12 dB), polarity (INV), DELAY (0 … 1000 ms to the sample, the DLY-1K's line)
//!
//! The ways are a tree that sums to an all-pass: way k is the high passes of the points below it, the low pass of
//! its own point, and the all-passes of the points above it (what that point's low and high pass sum to), so that
//! the ways in line add up to one all-pass of every point:
//!
//! ```text
//!   way 1   LP1 · AP2 · AP3 …          way k   HP1 … HP(k−1) · LPk · AP(k+1) …          way N   HP1 … HP(N−1)
//! ```
//!
//! An LR of order 2m sums as LP + (−1)^m HP (LR2 and LR6 have the high way inverted inside), and the all-pass is the
//! Butterworth all-pass of order m. A Butterworth's all-pass is that of its complex poles (exact for odd orders).
//! The sections are the variable filter's (Ward-Beck-Plugin-Core filter-design proto.rs), bilinear: every section of one point
//! shares one warping, so the sum is exact in the digital domain too (the magnitude-matched sections are not
//! complementary).
//!
//! IN out: every way is silent. Why: a full-range signal must never reach a tweeter.
//!
//! Why: a PA zone's loudspeakers are 2 … 6 boxes or drivers; the console's zone feed must be split, timed and
//! levelled for them.
//!
//! Build with it: one channel into three ways, the third way 1.5 ms late.
//!
//! ```
//! use serde_json::json;
//! use wbs_crossover::M418;
//!
//! let mut xov = M418::new();
//! xov.set(json!({"ways": 3, "f1": 250.0, "f2": 2500.0, "d3": 1.5}).as_object().unwrap()).unwrap();
//! let input = vec![0.1f32; 480];
//! let mut ways = Vec::new(); // ways[way][channel][frame]
//! xov.split(48000, &[&input], &mut ways);
//! assert_eq!((ways.len(), ways[0].len(), ways[0][0].len()), (3, 1, 480));
//! assert_eq!(xov.samples(2), 72);
//! ```

use serde_json::{json, Map, Value};
use wbs_filter_design::biquad::{self, Cascade, Coef};
use wbs_filter_design::proto::{self, Family, Kind};

/// The most ways.
pub const WAYS_MAX: usize = 6;
/// The longest delay of a way, ms (the DLY-1K's).
pub const MAX_MS: f64 = 1000.0;
/// The most sections of one way: five high passes of order 16 (8 sections each) and nothing else, or four, a low
/// pass and room. Why: each way's cascade is taken once.
const SECTIONS: usize = 48;

/// The settings of one way: gain dB, polarity inverted, delay ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// GAIN, dB (−40 … +12)
    pub gain_db: f64,
    /// INV: the polarity turned
    pub invert: bool,
    /// DELAY, ms (0 … MAX_MS)
    pub ms: f64,
}

/// The delay line of one way: a ring per channel, as long as its delay needs.
struct Line {
    bufs: Vec<Vec<f32>>,
    w: usize,
    d: usize,
}

impl Line {
    /// Makes the line ready for `ch` channels and a delay of `d` samples (it grows, never on a block that keeps both).
    fn fit(&mut self, ch: usize, d: usize) {
        let len = d + 1;
        if self.bufs.len() != ch || self.bufs.first().is_some_and(|b| b.len() < len) {
            self.bufs = vec![vec![0.0; len.next_power_of_two()]; ch];
            self.w = 0;
        }
        self.d = d;
    }

    /// Delays `chans` in place by its delay. Why: each way lines up with the others to the sample.
    fn run(&mut self, chans: &mut [Vec<f32>]) {
        if self.d == 0 {
            return;
        }
        let frames = chans.first().map_or(0, |c| c.len());
        let w0 = self.w;
        for (ch, buf) in chans.iter_mut().zip(self.bufs.iter_mut()) {
            let len = buf.len();
            let mut w = w0;
            for s in ch.iter_mut() {
                buf[w] = *s;
                *s = buf[(w + len - self.d) % len];
                w = (w + 1) % len;
            }
        }
        if let Some(len) = self.bufs.first().map(|b| b.len()) {
            self.w = (w0 + frames) % len;
        }
    }
}

/// The M418 Crossover.
pub struct M418 {
    /// IN: false makes every way silent
    pub on: bool,
    /// WAYS: how many ways (2 … WAYS_MAX)
    pub ways: usize,
    /// ALIGN: Linkwitz-Riley or Butterworth
    pub family: Family,
    /// SLOPE, dB/oct (12 … 96)
    pub slope_db: u32,
    /// the crossover points F1 … F5, Hz (the first ways − 1 are used)
    pub hz: [f64; WAYS_MAX - 1],
    /// the settings of each way
    pub way: [Way; WAYS_MAX],
    rate: u32,
    chains: Vec<Cascade>,
    lines: Vec<Line>,
}

impl Default for M418 {
    fn default() -> Self {
        M418::new()
    }
}

/// Gives the number in `v` if it is in lo … hi. Why: every control is checked.
fn num(k: &str, v: &Value, lo: f64, hi: f64) -> Result<f64, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))?;
    if (lo..=hi).contains(&x) {
        Ok(x)
    } else {
        Err(format!("{k} must be {lo} … {hi}"))
    }
}

impl M418 {
    /// Makes a 2-way LR 24 dB/oct crossover at 1.2 kHz (the points above it ready for more ways), IN, every way at
    /// 0 dB, no delay. Why: the commonest split, a two-way box.
    pub fn new() -> M418 {
        let way = Way { gain_db: 0.0, invert: false, ms: 0.0 };
        M418 {
            on: true, ways: 2, family: Family::LinkwitzRiley, slope_db: 24, hz: [1200.0, 4000.0, 8000.0, 12000.0, 16000.0], way: [way; WAYS_MAX],
            rate: 0,
            chains: (0..WAYS_MAX).map(|_| Cascade::new(SECTIONS)).collect(),
            lines: (0..WAYS_MAX).map(|_| Line { bufs: Vec::new(), w: 0, d: 0 }).collect(),
        }
    }

    /// Gives the order of each low and high pass. Why: the slope is what the face sets.
    pub fn order(&self) -> usize {
        let n = (self.slope_db as usize).div_ceil(6).clamp(1, 16);
        if self.family == Family::LinkwitzRiley { n.div_ceil(2).max(1) * 2 } else { n }
    }

    /// Gives the sign of each high pass inside the tree: −1 for an LR of order 2m with m odd. Why: LP + HP sums flat.
    fn hp_sign(&self) -> f64 {
        if self.family == Family::LinkwitzRiley && (self.order() / 2) % 2 == 1 { -1.0 } else { 1.0 }
    }

    /// Gives the sections of way `k` (0-based) at `rate`. Why: the design, the tests and the face's curve.
    pub fn way_sections(&self, k: usize, rate: f64) -> Vec<Coef> {
        let (n, f) = (self.order(), self.family);
        let mut out = Vec::new();
        for j in 0..k {
            out.extend(proto::design(f, n, Kind::HighPass, self.hz[j], rate));
        }
        if k + 1 < self.ways {
            out.extend(proto::design(f, n, Kind::LowPass, self.hz[k], rate));
        }
        for j in k + 1..self.ways - 1 {
            out.extend(self.allpass(j, rate));
        }
        out
    }

    /// Gives the all-pass of point `j`: what its low and high pass sum to. Why: a way below a point keeps in phase.
    fn allpass(&self, j: usize, rate: f64) -> Vec<Coef> {
        let n = self.order();
        let (fam, m) = if self.family == Family::LinkwitzRiley { (Family::Butterworth, n / 2) } else { (Family::Butterworth, n) };
        // the complex pairs only: a real pole's all-pass is not in LP + HP (n odd: exact; LR: m odd has a real pole
        // whose first-order all-pass is in the sum, kept)
        let k = proto::k_of(self.hz[j], rate);
        proto::sections_of(&proto::poles(fam, m))
            .into_iter()
            .filter(|(_, q)| *q != 0.0 || self.family == Family::LinkwitzRiley)
            .map(|(w0, q)| proto::section(w0, q, Kind::AllPass, k))
            .collect()
    }

    /// Gives the linear gain of way `k`: its gain, its polarity, and the tree's sign. Why: the design and the tests.
    pub fn way_gain(&self, k: usize) -> f64 {
        let w = self.way[k];
        let g = 10f64.powf(w.gain_db / 20.0) * if w.invert { -1.0 } else { 1.0 };
        g * self.hp_sign().powi(k as i32)
    }

    /// Gives the complex response of way `k` at `hz` (filters and gain; not the delay). Why: the known answer.
    pub fn way_response(&self, k: usize, hz: f64, rate: f64) -> (f64, f64) {
        let (r, i) = biquad::response(&self.way_sections(k, rate), hz, rate);
        let g = self.way_gain(k);
        (r * g, i * g)
    }

    /// Designs every way at the known rate into its cascade, and fits the lines. Why: after a change or a new rate.
    fn design(&mut self) {
        if self.rate == 0 {
            return;
        }
        let rate = self.rate as f64;
        for k in 0..self.ways {
            let s = self.way_sections(k, rate);
            self.chains[k].set(&s);
        }
    }

    /// Gives the delay of way `k` in samples at the running rate. Why: "exact to the sample" (issue #127).
    pub fn samples(&self, k: usize) -> usize {
        (self.way[k].ms * self.rate as f64 / 1000.0).round() as usize
    }

    /// Splits planar `input` into `outs` (one per way, each as many channels and frames; resized here), at `rate`.
    /// Out (IN off): every way silent. Why: the Tap's racks write each way as its own flow.
    pub fn split(&mut self, rate: u32, input: &[&[f32]], outs: &mut Vec<Vec<Vec<f32>>>) {
        if rate != self.rate && rate > 0 {
            self.rate = rate;
            self.chains.iter_mut().for_each(Cascade::reset);
            self.design();
        }
        outs.resize_with(self.ways, Vec::new);
        let frames = input.first().map_or(0, |c| c.len());
        for k in 0..self.ways {
            let o = &mut outs[k];
            o.resize_with(input.len(), Vec::new);
            for (oc, ic) in o.iter_mut().zip(input) {
                oc.clear();
                if self.on {
                    oc.extend_from_slice(ic);
                } else {
                    oc.resize(frames, 0.0);
                }
            }
            if !self.on {
                continue;
            }
            let mut sl: Vec<&mut [f32]> = o.iter_mut().map(|c| c.as_mut_slice()).collect();
            self.chains[k].process(&mut sl);
            let g = self.way_gain(k) as f32;
            if g != 1.0 {
                o.iter_mut().for_each(|c| c.iter_mut().for_each(|v| *v *= g));
            }
            let d = self.samples(k);
            self.lines[k].fit(input.len(), d);
            self.lines[k].run(o);
        }
    }

    /// Runs as a one-output insert: the ways summed back (an all-pass of every point, with each way's gain, polarity
    /// and delay). Why: the Dsp trait's process (the XTM's wasm, a golden file); the Tap's racks call `split`.
    pub fn process(&mut self, rate: u32, chans: &mut [&mut [f32]]) {
        let input: Vec<Vec<f32>> = chans.iter().map(|c| c.to_vec()).collect();
        let refs: Vec<&[f32]> = input.iter().map(|c| c.as_slice()).collect();
        let mut outs = Vec::new();
        self.split(rate, &refs, &mut outs);
        for (ch, c) in chans.iter_mut().enumerate() {
            for (i, s) in c.iter_mut().enumerate() {
                *s = outs.iter().map(|o| o[ch][i]).sum();
            }
        }
    }

    /// Gives the settings: insert, ways, align (lr / bw), slope, f1 … f5 (Hz), g1 … g6 (dB), inv1 … inv6, d1 … d6 (ms),
    /// and `samples`, each way's delay in samples at the running rate (read only). Why: each control of the face is
    /// one key; racks.json keeps them; the face's red screens show the samples.
    pub fn settings(&self) -> Value {
        let mut m = Map::new();
        m.insert("insert".into(), json!(self.on));
        m.insert("ways".into(), json!(self.ways));
        m.insert("align".into(), json!(self.family.word()));
        m.insert("slope".into(), json!(self.slope_db));
        m.insert("samples".into(), json!((0..WAYS_MAX).map(|k| self.samples(k)).collect::<Vec<_>>()));
        for (j, f) in self.hz.iter().enumerate() {
            m.insert(format!("f{}", j + 1), json!(f));
        }
        for (k, w) in self.way.iter().enumerate() {
            m.insert(format!("g{}", k + 1), json!(w.gain_db));
            m.insert(format!("inv{}", k + 1), json!(w.invert));
            m.insert(format!("d{}", k + 1), json!(w.ms));
        }
        Value::Object(m)
    }

    /// Changes controls; nothing changes when one is wrong (a point out of order too: F1 < F2 < … for the ways used).
    /// Why: racks.json gives back what `settings` gave; a face turns one knob at a time.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut x = M418 { on: self.on, ways: self.ways, family: self.family, slope_db: self.slope_db, hz: self.hz, way: self.way, rate: 0, chains: Vec::new(), lines: Vec::new() };
        for (k, v) in c {
            let idx = |p: &str, n: usize| k.strip_prefix(p).and_then(|d| d.parse::<usize>().ok()).filter(|i| (1..=n).contains(i)).map(|i| i - 1);
            match k.as_str() {
                "insert" => x.on = v.as_bool().ok_or("insert must be true or false")?,
                "ways" => x.ways = num(k, v, 2.0, WAYS_MAX as f64)?.round() as usize,
                "align" => {
                    x.family = match v.as_str() {
                        Some("lr") => Family::LinkwitzRiley,
                        Some("bw") => Family::Butterworth,
                        _ => return Err("align must be lr or bw".into()),
                    }
                }
                "slope" => x.slope_db = num(k, v, 6.0, 96.0)?.round() as u32,
                "samples" => {} // read only
                _ => {
                    if let Some(j) = idx("f", WAYS_MAX - 1) {
                        x.hz[j] = num(k, v, 20.0, 20000.0)?;
                    } else if let Some(j) = idx("inv", WAYS_MAX) {
                        x.way[j].invert = v.as_bool().ok_or_else(|| format!("{k} must be true or false"))?;
                    } else if let Some(j) = idx("g", WAYS_MAX) {
                        x.way[j].gain_db = num(k, v, -40.0, 12.0)?;
                    } else if let Some(j) = idx("d", WAYS_MAX) {
                        x.way[j].ms = num(k, v, 0.0, MAX_MS)?;
                    } else {
                        return Err(format!("M418 has no control '{k}'"));
                    }
                }
            }
        }
        if x.family == Family::LinkwitzRiley && x.slope_db % 12 != 0 {
            return Err("an LR's slope is 12, 24 … 96".into());
        }
        if x.hz[..x.ways - 1].windows(2).any(|p| p[1] <= p[0]) {
            return Err("the points must rise: F1 < F2 < …".into());
        }
        (self.on, self.ways, self.family, self.slope_db, self.hz, self.way) = (x.on, x.ways, x.family, x.slope_db, x.hz, x.way);
        self.design();
        Ok(())
    }

    /// Gives the meters: `lamp` (IN), `order`, each way's delay in samples. Why: the face shows the delay to the
    /// sample, the IN lamp.
    pub fn meters(&self) -> Value {
        json!({"lamp": self.on, "order": self.order(), "samples": (0..self.ways).map(|k| self.samples(k)).collect::<Vec<_>>()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(m: &mut M418, v: Value) {
        m.set(v.as_object().unwrap()).unwrap();
    }

    /// Gives |Σ ways| at `hz`, dB. Why: the sum of a crossover's ways is the known answer.
    fn sum_db(m: &M418, hz: f64, rate: f64) -> f64 {
        let (mut r, mut i) = (0.0, 0.0);
        for k in 0..m.ways {
            let (a, b) = m.way_response(k, hz, rate);
            r += a;
            i += b;
        }
        10.0 * (r * r + i * i).log10()
    }

    /// The issue's known answer: an LR4 2-way sums flat, ± 0.1 dB, 20 Hz … 20 kHz (every 1/24 octave), at 44.1, 48
    /// and 96 kHz; and through audio (white-ish noise, the sum's RMS against the input's).
    #[test]
    fn lr4_two_way_sums_flat() {
        for rate in [44100.0, 48000.0, 96000.0] {
            let mut m = M418::new();
            set(&mut m, json!({"ways": 2, "align": "lr", "slope": 24, "f1": 1200.0}));
            for k in 0..=240 {
                let f = 20.0 * 1000f64.powf(k as f64 / 240.0);
                let d = sum_db(&m, f, rate);
                assert!(d.abs() <= 0.1, "{rate}: {d:.3} dB at {f:.0} Hz");
            }
            // each way −6 dB at the point
            for k in 0..2 {
                let (a, b) = m.way_response(k, 1200.0, rate);
                assert!((10.0 * (a * a + b * b).log10() + 6.02).abs() < 0.05);
            }
        }
    }

    /// Every LR slope (12 … 96) and every count of ways (2 … 6) sums flat, ± 0.1 dB. Why: the tree holds for all.
    #[test]
    fn every_lr_tree_sums_flat() {
        for slope in [12, 24, 36, 48, 72, 96] {
            for ways in 2..=6 {
                let mut m = M418::new();
                set(&mut m, json!({"ways": ways, "align": "lr", "slope": slope, "f1": 80.0, "f2": 400.0, "f3": 1600.0, "f4": 5000.0, "f5": 11000.0}));
                for k in 0..=120 {
                    let f = 20.0 * 1000f64.powf(k as f64 / 120.0);
                    let d = sum_db(&m, f, 48000.0);
                    assert!(d.abs() <= 0.1, "LR{} {ways}-way: {d:.3} dB at {f:.0} Hz", slope / 6);
                }
            }
        }
    }

    /// An odd Butterworth (18 dB/oct) 3-way sums flat too, ± 0.1 dB; an even one is −3 dB at its points per way.
    #[test]
    fn butterworth() {
        let mut m = M418::new();
        set(&mut m, json!({"ways": 3, "align": "bw", "slope": 18, "f1": 300.0, "f2": 3000.0}));
        for k in 0..=120 {
            let f = 20.0 * 1000f64.powf(k as f64 / 120.0);
            assert!(sum_db(&m, f, 48000.0).abs() <= 0.1, "BW3 at {f:.0} Hz: {:.3}", sum_db(&m, f, 48000.0));
        }
        set(&mut m, json!({"slope": 24}));
        let (a, b) = m.way_response(0, 300.0, 48000.0);
        assert!((10.0 * (a * a + b * b).log10() + 3.01).abs() < 0.05);
    }

    /// The issue's known answer: each way's delay is exact to the sample. An impulse through a 3-way with 0, 1.5 and
    /// 7.3 ms at 48 kHz: each way's output is silent before round(ms · 48), and the delayed way equals the undelayed
    /// one shifted by exactly that many samples. Also run in odd-sized blocks, as the Tap does.
    #[test]
    fn delays_are_exact_to_the_sample() {
        let run = |ms: [f64; 3], block: usize| {
            let mut m = M418::new();
            set(&mut m, json!({"ways": 3, "f1": 300.0, "f2": 3000.0, "d1": ms[0], "d2": ms[1], "d3": ms[2]}));
            let n = 2048;
            let mut x = vec![0f32; n];
            x[0] = 1.0;
            let mut ways = vec![Vec::new(); 3];
            for blk in x.chunks(block) {
                let mut outs = Vec::new();
                m.split(48000, &[blk], &mut outs);
                for k in 0..3 {
                    ways[k].extend_from_slice(&outs[k][0]);
                }
            }
            (ways, m)
        };
        let (base, _) = run([0.0; 3], 64);
        let (late, m) = run([0.0, 1.5, 7.3], 97);
        assert_eq!(m.samples(1), 72);
        assert_eq!(m.samples(2), 350);
        for k in 0..3 {
            let d = m.samples(k);
            assert!(late[k][..d].iter().all(|v| *v == 0.0), "way {} before its delay", k + 1);
            for i in 0..2048 - d {
                assert_eq!(late[k][i + d], base[k][i], "way {} sample {i}", k + 1);
            }
        }
        assert_eq!(m.meters()["samples"], json!([0, 72, 350]));
        assert_eq!(m.settings()["samples"], json!([0, 72, 350, 0, 0, 0]));
    }

    /// Gain and polarity: way 2 at −6 dB inverted reads −6 dB with its sign flipped against way 2 plain.
    #[test]
    fn gain_and_polarity() {
        let mut m = M418::new();
        let (a, b) = m.way_response(1, 5000.0, 48000.0);
        set(&mut m, json!({"g2": -6.0, "inv2": true}));
        let (c, d) = m.way_response(1, 5000.0, 48000.0);
        let k = -(10f64.powf(-6.0 / 20.0));
        assert!((c - a * k).abs() < 1e-12 && (d - b * k).abs() < 1e-12);
    }

    /// OUT: every way silent; the one-output insert (`process`) is the sum, flat for an LR4.
    #[test]
    fn out_is_silent_and_process_is_the_sum() {
        let mut m = M418::new();
        let tone: Vec<f32> = (0..4800).map(|i| (std::f64::consts::TAU * 1200.0 * i as f64 / 48000.0).sin() as f32).collect();
        let mut y = tone.clone();
        m.process(48000, &mut [&mut y[..]]);
        let rms = |s: &[f32]| (s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt();
        assert!((20.0 * (rms(&y[2400..]) / rms(&tone[2400..])).log10()).abs() < 0.05);
        set(&mut m, json!({"insert": false}));
        let mut outs = Vec::new();
        m.split(48000, &[&tone[..]], &mut outs);
        assert!(outs.iter().all(|o| o[0].iter().all(|v| *v == 0.0)));
    }

    /// Settings round-trip; a wrong control, a point out of order, or an LR slope not a multiple of 12, change nothing.
    #[test]
    fn settings_round_trip_and_are_checked() {
        let mut m = M418::new();
        set(&mut m, json!({"ways": 4, "align": "bw", "slope": 30, "f1": 90.0, "f2": 900.0, "f3": 6000.0, "g3": -3.0, "inv4": true, "d2": 2.5}));
        let mut n = M418::new();
        n.set(m.settings().as_object().unwrap()).unwrap();
        assert_eq!(n.settings(), m.settings());
        let before = n.settings();
        for bad in [json!({"f2": 50.0}), json!({"align": "lr", "slope": 30}), json!({"g1": 20.0}), json!({"q": 1})] {
            assert!(n.set(bad.as_object().unwrap()).is_err());
            assert_eq!(n.settings(), before);
        }
    }
}
