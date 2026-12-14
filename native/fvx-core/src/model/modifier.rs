use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json, json};

use super::key::{Key, value_at};
use super::value::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModKind {
    Noise,
    Envelope,
    Cycles,
    Limits,
    Oscillator,
    Audio,
}

pub const MOD_KINDS: [(&str, ModKind, &str); 6] = [
    ("noise", ModKind::Noise, "Noise"),
    ("oscillator", ModKind::Oscillator, "Oscillator"),
    ("envelope", ModKind::Envelope, "Envelope"),
    ("cycles", ModKind::Cycles, "Cycles"),
    ("limits", ModKind::Limits, "Limits"),
    ("audio", ModKind::Audio, "Audio"),
];

impl ModKind {
    pub fn parse(s: &str) -> Option<ModKind> {
        let s = s.to_ascii_lowercase();
        let s = match s.as_str() {
            "loop" | "loops" | "cycle" => "cycles",
            "limit" | "clamp" => "limits",
            "lfo" | "wave" => "oscillator",
            "wiggle" => "noise",
            "audioreactive" | "sound" => "audio",
            x => x,
        };
        MOD_KINDS.iter().find(|x| x.0 == s).map(|x| x.1)
    }

    pub fn id(self) -> &'static str {
        MOD_KINDS.iter().find(|x| x.1 == self).map(|x| x.0).unwrap_or("noise")
    }

    pub fn label(self) -> &'static str {
        MOD_KINDS.iter().find(|x| x.1 == self).map(|x| x.2).unwrap_or("Modifier")
    }

    pub fn defaults(self) -> Map<String, Json> {
        let v = match self {
            ModKind::Noise => json!({"amplitude": 10.0, "frequency": 1.0, "octaves": 1.0, "roughness": 0.5, "seed": 1, "offset": 0.0, "blend": "add"}),
            ModKind::Oscillator => json!({"wave": "sine", "amplitude": 10.0, "frequency": 1.0, "phase": 0.0, "offset": 0.0, "duty": 50.0, "blend": "add"}),
            ModKind::Envelope => json!({"reference": 0.0, "points": [[0.0, 1.0], [1.0, 1.0]]}),
            ModKind::Cycles => json!({"before": "none", "after": "repeat", "countBefore": 0, "countAfter": 0}),
            ModKind::Limits => json!({"useMin": true, "min": 0.0, "useMax": true, "max": 100.0}),
            ModKind::Audio => json!({"layer": null, "lowHz": 20.0, "highHz": 200.0, "mode": "amplitude", "gain": 100.0, "offset": 0.0, "threshold": 0.0, "attack": 0.0, "release": 0.15, "sensitivity": 1.5, "minInterval": 0.2, "decay": 0.25, "blend": "add"}),
        };
        v.as_object().cloned().unwrap_or_default()
    }

    pub fn changes_time(self) -> bool {
        self == ModKind::Cycles
    }
}

fn on() -> bool {
    true
}

fn full() -> f64 {
    100.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Modifier {
    pub id: u64,
    pub kind: ModKind,
    #[serde(default = "on")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dim: Option<usize>,
    #[serde(default = "full")]
    pub influence: f64,
    #[serde(default)]
    pub params: Map<String, Json>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raw: Vec<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curve: Vec<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beats: Vec<f64>,
    #[serde(default)]
    pub rate: f64,
    #[serde(default)]
    pub start: f64,
}

impl Modifier {
    pub fn new(id: u64, kind: ModKind) -> Modifier {
        Modifier { id, kind, enabled: true, dim: None, influence: 100.0, params: kind.defaults(), raw: vec![], curve: vec![], beats: vec![], rate: 0.0, start: 0.0 }
    }

    pub fn f(&self, k: &str, d: f64) -> f64 {
        self.params.get(k).and_then(Json::as_f64).unwrap_or(d)
    }

    pub fn s(&self, k: &str, d: &'static str) -> String {
        self.params.get(k).and_then(Json::as_str).unwrap_or(d).to_ascii_lowercase()
    }

    pub fn b(&self, k: &str, d: bool) -> bool {
        self.params.get(k).and_then(Json::as_bool).unwrap_or(d)
    }

    pub fn to_json(&self) -> Json {
        json!({
            "id": self.id, "kind": self.kind.id(), "label": self.kind.label(), "enabled": self.enabled, "dim": self.dim,
            "influence": self.influence, "params": self.params,
            "analysed": !self.raw.is_empty(), "beats": if self.kind == ModKind::Audio { json!(self.beats.len()) } else { Json::Null },
        })
    }

    fn curve_at(&self, t: f64) -> f64 {
        if self.curve.is_empty() || self.rate <= 0.0 {
            return 0.0;
        }
        let x = (t - self.start) * self.rate;
        if x <= 0.0 {
            return self.curve[0] as f64;
        }
        let i = x.floor() as usize;
        if i + 1 >= self.curve.len() {
            return *self.curve.last().unwrap_or(&0.0) as f64;
        }
        let f = x - i as f64;
        self.curve[i] as f64 * (1.0 - f) + self.curve[i + 1] as f64 * f
    }

    fn signal(&self, t: f64, d: usize) -> f64 {
        use std::f64::consts::PI;
        match self.kind {
            ModKind::Noise => {
                let seed = self.f("seed", 1.0).max(0.0) as u64 * 7919 + d as u64 * 104_729;
                let oct = self.f("octaves", 1.0).clamp(1.0, 8.0);
                self.f("amplitude", 10.0) * 1.5 * crate::expr::noise::wiggle1(t + self.f("offset", 0.0), self.f("frequency", 1.0).max(0.0), oct, self.f("roughness", 0.5).clamp(0.0, 1.0), seed)
            }
            ModKind::Oscillator => {
                let ph = (t * self.f("frequency", 1.0) + self.f("phase", 0.0) / 360.0).rem_euclid(1.0);
                let duty = (self.f("duty", 50.0) / 100.0).clamp(0.01, 0.99);
                let w = match self.s("wave", "sine").as_str() {
                    "triangle" | "tri" => 1.0 - 4.0 * (ph - 0.5).abs(),
                    "square" => {
                        if ph < duty {
                            1.0
                        } else {
                            -1.0
                        }
                    }
                    "sawtooth" | "saw" => 2.0 * ph - 1.0,
                    _ => (2.0 * PI * ph).sin(),
                };
                self.f("offset", 0.0) + self.f("amplitude", 10.0) * w
            }
            ModKind::Audio => self.f("offset", 0.0) + self.f("gain", 100.0) * self.curve_at(t),
            _ => 0.0,
        }
    }

    fn envelope_gain(&self, t: f64) -> f64 {
        let mut pts: Vec<(f64, f64)> = self
            .params
            .get("points")
            .and_then(Json::as_array)
            .map(|a| a.iter().filter_map(|p| Some((p.get(0)?.as_f64()?, p.get(1)?.as_f64()?))).collect())
            .unwrap_or_default();
        if pts.is_empty() {
            return 1.0;
        }
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        if t <= pts[0].0 {
            return pts[0].1;
        }
        for w in pts.windows(2) {
            if t <= w[1].0 {
                let span = (w[1].0 - w[0].0).max(1e-9);
                let u = (t - w[0].0) / span;
                let u = u * u * (3.0 - 2.0 * u);
                return w[0].1 + (w[1].1 - w[0].1) * u;
            }
        }
        pts[pts.len() - 1].1
    }

    fn apply_value(&self, t: f64, c: &mut [f64]) {
        let mix = (self.influence / 100.0).clamp(0.0, 1.0);
        for (d, x) in c.iter_mut().enumerate() {
            if self.dim.is_some_and(|k| k != d) {
                continue;
            }
            let base = *x;
            let out = match self.kind {
                ModKind::Noise | ModKind::Oscillator | ModKind::Audio => {
                    let s = self.signal(t, d);
                    match self.s("blend", "add").as_str() {
                        "multiply" => base * s / 100.0,
                        "replace" => s,
                        _ => base + s,
                    }
                }
                ModKind::Envelope => {
                    let r = self.f("reference", 0.0);
                    r + (base - r) * self.envelope_gain(t)
                }
                ModKind::Limits => {
                    let mut v = base;
                    if self.b("useMin", true) {
                        v = v.max(self.f("min", 0.0));
                    }
                    if self.b("useMax", true) {
                        v = v.min(self.f("max", 100.0));
                    }
                    v
                }
                ModKind::Cycles => base,
            };
            *x = base + (out - base) * mix;
        }
    }
}

fn cycle_side(keys: &[Key], m: &Modifier, t: f64) -> Option<(f64, f64)> {
    let (t0, t1) = (keys.first()?.time, keys.last()?.time);
    let period = t1 - t0;
    if period <= 1e-9 || (t >= t0 && t <= t1) {
        return None;
    }
    let after = t > t1;
    let mode = m.s(if after { "after" } else { "before" }, if after { "repeat" } else { "none" });
    if mode == "none" {
        return None;
    }
    let count = m.f(if after { "countAfter" } else { "countBefore" }, 0.0).max(0.0).floor();
    let rel = (t - t0) / period;
    let mut n = rel.floor();
    let mut frac = rel - n;
    if count > 0.0 {
        let limit = if after { count } else { -count };
        if (after && n > limit) || (!after && n < limit) {
            n = limit;
            frac = if after { 1.0 } else { 0.0 };
        }
    }
    let local = match mode.as_str() {
        "mirror" | "pingpong" if (n as i64).rem_euclid(2) == 1 => t1 - frac * period,
        _ => t0 + frac * period,
    };
    let cycles = if mode == "offset" || mode == "repeatoffset" { n } else { 0.0 };
    Some((local, cycles))
}

pub fn has_time_modifiers(mods: &[Modifier]) -> bool {
    mods.iter().any(|m| m.enabled && m.kind.changes_time())
}

pub fn cycled(keys: &[Key], mods: &[Modifier], spatial: bool, t: f64) -> Option<Value> {
    let m = mods.iter().find(|m| m.enabled && m.kind == ModKind::Cycles)?;
    let (local, n) = cycle_side(keys, m, t)?;
    let v = value_at(keys, local, spatial)?;
    if n == 0.0 || !v.is_numeric() {
        return Some(v);
    }
    let (a, b) = (keys.first()?.value.components(), keys.last()?.value.components());
    let c: Vec<f64> = v.components().iter().enumerate().map(|(d, x)| x + n * (b.get(d).copied().unwrap_or(0.0) - a.get(d).copied().unwrap_or(0.0))).collect();
    Some(v.with_components(&c))
}

pub fn apply(mods: &[Modifier], t: f64, v: Value) -> Value {
    if !v.is_numeric() || !mods.iter().any(|m| m.enabled && !m.kind.changes_time()) {
        return v;
    }
    let mut c = v.components();
    for m in mods.iter().filter(|m| m.enabled && !m.kind.changes_time()) {
        m.apply_value(t, &mut c);
    }
    v.with_components(&c)
}

pub fn shape_audio(m: &mut Modifier) {
    let rate = m.rate;
    if m.raw.is_empty() || rate <= 0.0 {
        m.curve.clear();
        m.beats.clear();
        return;
    }
    let thr = m.f("threshold", 0.0).clamp(0.0, 0.99);
    let mode = m.s("mode", "amplitude");
    let mut beats = vec![];
    let mut out = Vec::with_capacity(m.raw.len());
    if mode == "beat" || mode == "beats" {
        let sens = m.f("sensitivity", 1.5).max(1.0);
        let gap = m.f("minInterval", 0.2).max(0.0);
        let decay = m.f("decay", 0.25).max(1e-3);
        let win = ((rate * 0.5).round() as usize).max(2);
        let flux: Vec<f64> = (0..m.raw.len()).map(|i| (m.raw[i] as f64 - if i == 0 { 0.0 } else { m.raw[i - 1] as f64 }).max(0.0)).collect();
        let mut last = f64::NEG_INFINITY;
        for i in 0..flux.len() {
            let lo = i.saturating_sub(win);
            let mean = if i == lo { 0.0 } else { flux[lo..i].iter().sum::<f64>() / (i - lo) as f64 };
            let t = m.start + i as f64 / rate;
            let peak = (i == 0 || flux[i] >= flux[i - 1]) && (i + 1 >= flux.len() || flux[i] >= flux[i + 1]);
            if peak && flux[i] > mean * sens + 1e-4 && m.raw[i] as f64 >= thr && t - last >= gap {
                beats.push(t);
                last = t;
            }
        }
        let mut b = 0;
        for i in 0..m.raw.len() {
            let t = m.start + i as f64 / rate;
            while b + 1 < beats.len() && beats[b + 1] <= t {
                b += 1;
            }
            let v = match beats.get(b) {
                Some(&tb) if tb <= t => (-(t - tb) / decay).exp(),
                _ => 0.0,
            };
            out.push(v as f32);
        }
    } else {
        let a = m.f("attack", 0.0).max(0.0);
        let r = m.f("release", 0.15).max(0.0);
        let ka = if a > 0.0 { 1.0 - (-1.0 / (a * rate)).exp() } else { 1.0 };
        let kr = if r > 0.0 { 1.0 - (-1.0 / (r * rate)).exp() } else { 1.0 };
        let mut y = 0.0f64;
        for &x in &m.raw {
            let x = ((x as f64 - thr) / (1.0 - thr)).max(0.0);
            y += (x - y) * if x > y { ka } else { kr };
            out.push(y as f32);
        }
    }
    m.curve = out;
    m.beats = beats;
}

pub fn next_id(mods: &[Modifier]) -> u64 {
    mods.iter().map(|m| m.id).max().unwrap_or(0) + 1
}
