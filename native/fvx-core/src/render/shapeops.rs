use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;
use i_overlay::mesh::float::outline::offset::OutlineOffset;
use i_overlay::mesh::float::style::{LineJoin, OutlineStyle};

use crate::expr::noise;
use crate::geom::Mat3;
use crate::model::path::BezPath;
use crate::model::value::{GradStop, Gradient};

type Contour = Vec<[f64; 2]>;

pub fn contours(paths: &[BezPath], tol: f64) -> Vec<Contour> {
    paths
        .iter()
        .filter(|p| p.vertices.len() >= 2)
        .map(|p| {
            let mut pts = p.flatten(tol);
            if pts.len() > 1 && pts.first() == pts.last() {
                pts.pop();
            }
            pts
        })
        .filter(|c| c.len() >= 3)
        .collect()
}

fn from_shapes(shapes: Vec<Vec<Vec<[f64; 2]>>>) -> Vec<BezPath> {
    shapes.into_iter().flatten().filter(|c| c.len() >= 3).map(|c| BezPath::polygon(&c, true)).collect()
}

fn tol_for(paths: &[BezPath]) -> f64 {
    let b = paths.iter().fold(None, |acc, p| crate::model::path::union_bounds(acc, p.bounds()));
    match b {
        Some(b) => ((b[2] - b[0]).max(b[3] - b[1]) / 2000.0).clamp(0.05, 0.5),
        None => 0.25,
    }
}

pub fn merge(paths: &[BezPath], mode: u32) -> Vec<BezPath> {
    if paths.is_empty() {
        return vec![];
    }
    let tol = tol_for(paths);
    let cs = contours(paths, tol);
    if cs.is_empty() {
        return vec![];
    }
    let rule = match mode {
        2 => OverlayRule::Difference,
        3 => OverlayRule::Intersect,
        4 => OverlayRule::Xor,
        _ => OverlayRule::Union,
    };
    if mode == 0 {
        let empty: Vec<Contour> = vec![];
        return from_shapes(cs.overlay(&empty, OverlayRule::Subject, FillRule::NonZero));
    }
    let mut acc: Vec<Vec<Contour>> = cs[0].overlay(&Vec::<Contour>::new(), OverlayRule::Subject, FillRule::NonZero);
    for c in &cs[1..] {
        let clip: Vec<Contour> = vec![c.clone()];
        acc = acc.overlay(&clip, rule, FillRule::NonZero);
    }
    from_shapes(acc)
}

pub fn offset(paths: &[BezPath], amount: f64, join: u32, miter: f64, copies: f64, copy_offset: f64) -> Vec<BezPath> {
    let n = copies.round().max(0.0) as usize;
    if n == 0 {
        return paths.to_vec();
    }
    let tol = tol_for(paths);
    let mut out = vec![];
    for p in paths {
        if !p.closed {
            out.extend(offset_open(p, amount, n, copy_offset));
            continue;
        }
        let cs = contours(std::slice::from_ref(p), tol);
        for k in 0..n {
            let d = amount * (k as f64 + 1.0 + copy_offset);
            if d.abs() < 1e-9 {
                out.push(p.clone());
                continue;
            }
            let lj = match join {
                1 => LineJoin::Round(0.1),
                2 => LineJoin::Bevel,
                _ => LineJoin::Miter((1.0 / miter.max(1.0)).asin() * 2.0),
            };
            let style = OutlineStyle::new(d).line_join(lj);
            let shapes = cs.outline(&style);
            out.extend(from_shapes(shapes));
        }
    }
    out
}

fn offset_open(p: &BezPath, amount: f64, n: usize, copy_offset: f64) -> Vec<BezPath> {
    let pts = p.flatten(0.25);
    if pts.len() < 2 {
        return vec![p.clone()];
    }
    let normals = normals(&pts, false);
    (0..n)
        .map(|k| {
            let d = amount * (k as f64 + 1.0 + copy_offset);
            let q: Vec<[f64; 2]> = pts.iter().zip(&normals).map(|(a, nn)| [a[0] + nn[0] * d, a[1] + nn[1] * d]).collect();
            BezPath::polygon(&q, false)
        })
        .collect()
}

fn normals(pts: &[[f64; 2]], closed: bool) -> Vec<[f64; 2]> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let prev = if i > 0 { pts[i - 1] } else if closed { pts[n - 1] } else { pts[i] };
            let next = if i + 1 < n { pts[i + 1] } else if closed { pts[0] } else { pts[i] };
            let d = [next[0] - prev[0], next[1] - prev[1]];
            let l = d[0].hypot(d[1]).max(1e-12);
            [d[1] / l, -d[0] / l]
        })
        .collect()
}

fn centroid(p: &BezPath) -> [f64; 2] {
    let n = p.vertices.len().max(1) as f64;
    let s = p.vertices.iter().fold([0.0, 0.0], |a, v| [a[0] + v[0], a[1] + v[1]]);
    [s[0] / n, s[1] / n]
}

pub fn pucker_bloat(paths: &[BezPath], amount: f64) -> Vec<BezPath> {
    let k = amount / 100.0;
    if k.abs() < 1e-9 {
        return paths.to_vec();
    }
    paths
        .iter()
        .map(|p| {
            let c = centroid(p);
            let mut q = p.clone().normalized();
            for i in 0..q.vertices.len() {
                let v = q.vertices[i];
                let a_in = [v[0] + q.ins[i][0], v[1] + q.ins[i][1]];
                let a_out = [v[0] + q.outs[i][0], v[1] + q.outs[i][1]];
                let nv = [v[0] + (c[0] - v[0]) * k, v[1] + (c[1] - v[1]) * k];
                let ni = [a_in[0] - (c[0] - a_in[0]) * k, a_in[1] - (c[1] - a_in[1]) * k];
                let no = [a_out[0] - (c[0] - a_out[0]) * k, a_out[1] - (c[1] - a_out[1]) * k];
                q.vertices[i] = nv;
                q.ins[i] = [ni[0] - nv[0], ni[1] - nv[1]];
                q.outs[i] = [no[0] - nv[0], no[1] - nv[1]];
            }
            q
        })
        .collect()
}

pub fn twist(paths: &[BezPath], angle: f64, center: [f64; 2]) -> Vec<BezPath> {
    if angle.abs() < 1e-9 {
        return paths.to_vec();
    }
    let tol = tol_for(paths) * 8.0;
    let all: Vec<Vec<[f64; 2]>> = paths.iter().map(|p| dense(p, tol.max(1.0))).collect();
    let r = all.iter().flatten().map(|q| (q[0] - center[0]).hypot(q[1] - center[1])).fold(0.0f64, f64::max).max(1e-6);
    paths
        .iter()
        .zip(all)
        .map(|(p, pts)| {
            let mut pts = pts;
            if p.closed && pts.len() > 1 && pts.first() == pts.last() {
                pts.pop();
            }
            let q: Vec<[f64; 2]> = pts
                .iter()
                .map(|v| {
                    let dx = v[0] - center[0];
                    let dy = v[1] - center[1];
                    let d = dx.hypot(dy);
                    let a = (angle * (1.0 - (d / r).min(1.0))).to_radians();
                    let (s, c) = a.sin_cos();
                    [center[0] + dx * c - dy * s, center[1] + dx * s + dy * c]
                })
                .collect();
            BezPath::polygon(&q, p.closed)
        })
        .collect()
}

fn dense(p: &BezPath, step: f64) -> Vec<[f64; 2]> {
    let mut out = vec![];
    if p.vertices.is_empty() {
        return out;
    }
    out.push(p.vertices[0]);
    for i in 0..p.segments() {
        let s = p.segment(i);
        let l = crate::model::path::dist(s[0], s[1]) + crate::model::path::dist(s[1], s[2]) + crate::model::path::dist(s[2], s[3]);
        let n = ((l / step).ceil() as usize).clamp(1, 512);
        for k in 1..=n {
            out.push(crate::model::path::cubic(&s, k as f64 / n as f64));
        }
    }
    out
}

fn seg_samples(p: &BezPath, per_seg: usize) -> Vec<([f64; 2], [f64; 2], bool)> {
    let mut out = vec![];
    let segs = p.segments();
    for i in 0..segs {
        let s = p.segment(i);
        for k in 0..per_seg {
            let t = k as f64 / per_seg as f64;
            let pt = crate::model::path::cubic(&s, t);
            let e = 1e-3;
            let a = crate::model::path::cubic(&s, (t - e).max(0.0));
            let b = crate::model::path::cubic(&s, (t + e).min(1.0));
            out.push((pt, [b[0] - a[0], b[1] - a[1]], k == 0));
        }
    }
    if !p.closed && let Some(last) = p.vertices.last() {
        let s = p.segment(segs.saturating_sub(1));
        out.push((*last, [s[3][0] - s[2][0], s[3][1] - s[2][1]], true));
    }
    out
}

fn smooth_handles(pts: &[[f64; 2]], closed: bool) -> (Vec<[f64; 2]>, Vec<[f64; 2]>) {
    let n = pts.len();
    let mut ins = vec![[0.0; 2]; n];
    let mut outs = vec![[0.0; 2]; n];
    for i in 0..n {
        let prev = if i > 0 { pts[i - 1] } else if closed { pts[n - 1] } else { continue };
        let next = if i + 1 < n { pts[i + 1] } else if closed { pts[0] } else { continue };
        let t = [(next[0] - prev[0]) / 6.0, (next[1] - prev[1]) / 6.0];
        ins[i] = [-t[0], -t[1]];
        outs[i] = t;
    }
    (ins, outs)
}

pub fn zigzag(paths: &[BezPath], size: f64, ridges: f64, smooth: bool) -> Vec<BezPath> {
    let per = ridges.round().max(0.0) as usize + 1;
    paths
        .iter()
        .map(|p| {
            let samples = seg_samples(p, per);
            let mut pts = vec![];
            for (i, (pt, tan, _)) in samples.iter().enumerate() {
                let l = tan[0].hypot(tan[1]).max(1e-12);
                let nrm = [tan[1] / l, -tan[0] / l];
                let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                pts.push([pt[0] + nrm[0] * size * sign, pt[1] + nrm[1] * size * sign]);
            }
            if smooth {
                let (ins, outs) = smooth_handles(&pts, p.closed);
                BezPath { vertices: pts, ins, outs, closed: p.closed }
            } else {
                BezPath::polygon(&pts, p.closed)
            }
        })
        .collect()
}

pub fn noise1(seed: u64, channel: u64, x: f64) -> f64 {
    let i = x.floor();
    let t = x - i;
    let a = noise::unit(noise::hash(&[seed, channel, i as i64 as u64])) * 2.0 - 1.0;
    let b = noise::unit(noise::hash(&[seed, channel, (i as i64 + 1) as u64])) * 2.0 - 1.0;
    let w = t * t * (3.0 - 2.0 * t);
    a + (b - a) * w
}

pub struct Wiggle {
    pub size: f64,
    pub detail: f64,
    pub smooth: bool,
    pub wps: f64,
    pub correlation: f64,
    pub temporal: f64,
    pub spatial: f64,
    pub seed: f64,
}

pub fn wiggle_paths(paths: &[BezPath], w: &Wiggle, t: f64) -> Vec<BezPath> {
    let per = (w.detail.round().max(0.0) as usize).max(1);
    let seed = w.seed.to_bits() ^ 0x5157;
    let x = t * w.wps + w.temporal / 360.0;
    let corr = (w.correlation / 100.0).clamp(0.0, 1.0);
    let mut idx = 0u64;
    paths
        .iter()
        .map(|p| {
            let samples = seg_samples(p, per);
            let mut pts = vec![];
            for (pt, _, _) in samples {
                idx += 1;
                let sp = w.spatial / 360.0 * idx as f64;
                let dx = corr * noise1(seed, 1, x) + (1.0 - corr) * noise1(seed, idx * 2 + 10, x + sp);
                let dy = corr * noise1(seed, 2, x) + (1.0 - corr) * noise1(seed, idx * 2 + 11, x + sp);
                pts.push([pt[0] + dx * w.size, pt[1] + dy * w.size]);
            }
            if p.closed && pts.len() > 1 && pts.first() == pts.last() {
                pts.pop();
            }
            if w.smooth {
                let (ins, outs) = smooth_handles(&pts, p.closed);
                BezPath { vertices: pts, ins, outs, closed: p.closed }
            } else {
                BezPath::polygon(&pts, p.closed)
            }
        })
        .collect()
}

pub struct WiggleXf {
    pub wps: f64,
    pub correlation: f64,
    pub temporal: f64,
    pub spatial: f64,
    pub seed: f64,
    pub anchor: [f64; 2],
    pub position: [f64; 2],
    pub scale: [f64; 2],
    pub rotation: f64,
}

pub fn wiggle_matrix(w: &WiggleXf, t: f64, instance: usize) -> Mat3 {
    let seed = w.seed.to_bits() ^ 0x77f;
    let x = t * w.wps + w.temporal / 360.0;
    let corr = (w.correlation / 100.0).clamp(0.0, 1.0);
    let sp = w.spatial / 360.0 * instance as f64;
    let n = |ch: u64| corr * noise1(seed, ch, x) + (1.0 - corr) * noise1(seed, ch + 100 * (instance as u64 + 1), x + sp);
    let px = w.position[0] * n(1);
    let py = w.position[1] * n(2);
    let sx = 1.0 + w.scale[0] / 100.0 * n(3);
    let sy = 1.0 + w.scale[1] / 100.0 * n(4);
    let r = w.rotation * n(5);
    Mat3::translate(px, py) * Mat3::translate(w.anchor[0], w.anchor[1]) * Mat3::rotate_deg(r) * Mat3::scale(sx, sy) * Mat3::translate(-w.anchor[0], -w.anchor[1])
}

#[derive(Clone, Debug)]
pub struct Taper {
    pub percent: bool,
    pub start_len: f64,
    pub end_len: f64,
    pub start_w: f64,
    pub end_w: f64,
    pub start_ease: f64,
    pub end_ease: f64,
    pub taper_offset: f64,
    pub profile: Vec<(f64, f64)>,
    pub offset: f64,
    pub profile_start: f64,
    pub profile_end: f64,
    pub repeat: u32,
}

impl Taper {
    pub fn plain() -> Self {
        Taper { percent: false, start_len: 0.0, end_len: 0.0, start_w: 100.0, end_w: 100.0, start_ease: 0.0, end_ease: 0.0, taper_offset: 0.0, profile: vec![], offset: 0.0, profile_start: 0.0, profile_end: 100.0, repeat: 0 }
    }

    pub fn active(&self) -> bool {
        (self.start_len > 0.0 && self.start_w < 100.0) || (self.end_len > 0.0 && self.end_w < 100.0) || !self.profile.is_empty()
    }

    pub fn width_at(&self, t: f64) -> f64 {
        if self.profile.is_empty() {
            return 1.0;
        }
        profile_at(&self.profile, profile_pos(t, self.offset, self.profile_start, self.profile_end, self.repeat))
    }
}

pub fn profile_pos(t: f64, offset: f64, start: f64, end: f64, repeat: u32) -> f64 {
    let span = (end - start) / 100.0;
    if span.abs() < 1e-6 {
        return if t * 100.0 < start { 0.0 } else { 1.0 };
    }
    let u = (t - offset / 100.0 - start / 100.0) / span;
    match repeat {
        1 => u.rem_euclid(1.0),
        2 => {
            let m = u.rem_euclid(2.0);
            if m > 1.0 { 2.0 - m } else { m }
        }
        _ => u.clamp(0.0, 1.0),
    }
}

pub fn parse_profile(s: &str) -> Vec<(f64, f64)> {
    let mut v: Vec<(f64, f64)> = s
        .split([',', ';', '\n'])
        .filter_map(|part| {
            let mut it = part.split(':');
            let t = it.next()?.trim().trim_end_matches('%').parse::<f64>().ok()?;
            let w = it.next()?.trim().trim_end_matches('%').parse::<f64>().ok()?;
            Some((if t > 1.0 { t / 100.0 } else { t }.clamp(0.0, 1.0), w.max(0.0)))
        })
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

pub fn profile_at(p: &[(f64, f64)], t: f64) -> f64 {
    match p {
        [] => 1.0,
        [one] => one.1 / 100.0,
        _ => {
            if t <= p[0].0 {
                return p[0].1 / 100.0;
            }
            for w in p.windows(2) {
                if t <= w[1].0 {
                    let u = if w[1].0 > w[0].0 { (t - w[0].0) / (w[1].0 - w[0].0) } else { 1.0 };
                    let u = u * u * (3.0 - 2.0 * u);
                    return (w[0].1 + (w[1].1 - w[0].1) * u) / 100.0;
                }
            }
            p[p.len() - 1].1 / 100.0
        }
    }
}

#[derive(Clone, Debug)]
pub struct WaveSpec {
    pub amount: f64,
    pub cycles_units: bool,
    pub wavelength: f64,
    pub cycles: f64,
    pub phase: f64,
}

fn ease_ramp(t: f64, ease: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    let s = t * t * (3.0 - 2.0 * t);
    t + (s - t) * (ease / 100.0).clamp(0.0, 1.0)
}

#[derive(Clone, Debug)]
pub struct GradMap {
    pub offset: f64,
    pub reps: f64,
    pub wrap: u32,
    pub invert: bool,
    pub bands: u32,
    pub nearest: bool,
}

impl GradMap {
    pub fn plain() -> Self {
        GradMap { offset: 0.0, reps: 1.0, wrap: 0, invert: false, bands: 256, nearest: false }
    }

    pub fn is_plain(&self) -> bool {
        self.offset == 0.0 && (self.reps - 1.0).abs() < 1e-9 && !self.invert && !self.nearest && self.bands >= 256
    }

    pub fn position(&self, u: f64) -> f64 {
        let u = if self.invert { 1.0 - u } else { u };
        let u = u * self.reps.max(0.0) + self.offset / 100.0;
        match self.wrap {
            1 => {
                let r = u.rem_euclid(1.0);
                if r == 0.0 && u > 0.0 { 1.0 } else { r }
            }
            2 => {
                let m = u.rem_euclid(2.0);
                if m > 1.0 { 2.0 - m } else { m }
            }
            _ => u.clamp(0.0, 1.0),
        }
    }

    pub fn color(&self, g: &Gradient, u: f64) -> [f64; 4] {
        let x = self.position(u);
        if self.bands < 2 {
            return g.sample(0.5);
        }
        let n = self.bands as f64;
        if self.nearest {
            return g.sample((x * n).floor().min(n - 1.0) / (n - 1.0));
        }
        let f = x * (n - 1.0);
        let i = f.floor().clamp(0.0, n - 2.0);
        let (a, b) = (g.sample(i / (n - 1.0)), g.sample((i + 1.0) / (n - 1.0)));
        let k = f - i;
        [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k, a[3] + (b[3] - a[3]) * k]
    }

    pub fn bake(&self, g: &Gradient) -> Gradient {
        if self.is_plain() {
            return g.clone();
        }
        const N: usize = 512;
        Gradient {
            stops: (0..N)
                .map(|i| {
                    let u = i as f64 / (N - 1) as f64;
                    GradStop { pos: u, color: self.color(g, u) }
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct AlongGrad {
    pub across: bool,
    pub grad: Gradient,
    pub map: GradMap,
}

#[derive(Clone, Debug)]
pub struct StrokeSpec {
    pub width: f64,
    pub cap: u32,
    pub taper: Taper,
    pub wave: WaveSpec,
    pub dashes: Vec<f64>,
    pub dash_offset: f64,
    pub along: Option<AlongGrad>,
}

struct Line {
    pts: Vec<[f64; 2]>,
    nrm: Vec<[f64; 2]>,
    cum: Vec<f64>,
    total: f64,
    closed: bool,
}

impl Line {
    fn of(path: &BezPath) -> Option<Line> {
        let mut coarse = path.flatten(0.2);
        if path.closed && coarse.len() > 1 {
            if coarse.first() == coarse.last() {
                coarse.pop();
            }
            coarse.push(coarse[0]);
        }
        let mut pts: Vec<[f64; 2]> = coarse.first().copied().into_iter().collect();
        for w in coarse.windows(2) {
            let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / 3.0).ceil().max(1.0) as usize;
            for k in 1..=n {
                let u = k as f64 / n as f64;
                pts.push([w[0][0] + (w[1][0] - w[0][0]) * u, w[0][1] + (w[1][1] - w[0][1]) * u]);
            }
        }
        if pts.len() < 2 {
            return None;
        }
        let mut cum = vec![0.0];
        for i in 1..pts.len() {
            cum.push(cum[i - 1] + (pts[i][0] - pts[i - 1][0]).hypot(pts[i][1] - pts[i - 1][1]));
        }
        let total = cum[cum.len() - 1];
        if total <= 1e-9 {
            return None;
        }
        let closed = path.closed && pts.len() > 2;
        let nrm = if closed {
            let mut n = normals(&pts[..pts.len() - 1], true);
            n.push(n[0]);
            n
        } else {
            normals(&pts, false)
        };
        Some(Line { pts, nrm, cum, total, closed })
    }

    fn at(&self, s: f64) -> ([f64; 2], [f64; 2]) {
        let i = match self.cum.binary_search_by(|c| c.total_cmp(&s)) {
            Ok(i) => return (self.pts[i], self.nrm[i]),
            Err(i) => i.clamp(1, self.pts.len() - 1),
        };
        let (a, b) = (i - 1, i);
        let u = ((s - self.cum[a]) / (self.cum[b] - self.cum[a]).max(1e-12)).clamp(0.0, 1.0);
        let p = [self.pts[a][0] + (self.pts[b][0] - self.pts[a][0]) * u, self.pts[a][1] + (self.pts[b][1] - self.pts[a][1]) * u];
        let n = [self.nrm[a][0] + (self.nrm[b][0] - self.nrm[a][0]) * u, self.nrm[a][1] + (self.nrm[b][1] - self.nrm[a][1]) * u];
        let l = n[0].hypot(n[1]).max(1e-12);
        (p, [n[0] / l, n[1] / l])
    }

    fn span(&self, a: f64, b: f64) -> Vec<([f64; 2], [f64; 2], f64)> {
        let (p, n) = self.at(a);
        let mut v = vec![(p, n, a)];
        for i in 0..self.pts.len() {
            if self.cum[i] > a + 1e-9 && self.cum[i] < b - 1e-9 {
                v.push((self.pts[i], self.nrm[i], self.cum[i]));
            }
        }
        let (p, n) = self.at(b);
        v.push((p, n, b));
        v
    }
}

fn dash_ranges(total: f64, dashes: &[f64], offset: f64) -> Vec<(f64, f64)> {
    let period: f64 = dashes.iter().map(|d| d.max(0.0)).sum();
    if dashes.len() < 2 || period <= 1e-6 {
        return vec![(0.0, total)];
    }
    let mut out = vec![];
    let mut pos = -offset.rem_euclid(period);
    let mut k = 0usize;
    while pos < total && out.len() < 200_000 {
        let len = dashes[k % dashes.len()].max(0.0);
        if k.is_multiple_of(2) {
            let (a, b) = (pos.max(0.0), (pos + len).min(total));
            if b - a > 1e-6 {
                out.push((a, b));
            }
        }
        pos += len;
        k += 1;
    }
    out
}

fn half_at(spec: &StrokeSpec, total: f64, closed: bool, d: f64) -> f64 {
    let t = &spec.taper;
    let w = &spec.wave;
    let mut f = t.width_at(d / total);
    let (sl, el) = if t.percent { (t.start_len / 100.0 * total, t.end_len / 100.0 * total) } else { (t.start_len, t.end_len) };
    let off = if t.percent { t.taper_offset / 100.0 * total } else { t.taper_offset };
    let x = if closed { (d - off).rem_euclid(total) } else { d - off };
    if sl > 1e-9 && x < sl {
        let u = ease_ramp(x / sl, t.start_ease);
        f *= t.start_w / 100.0 + (1.0 - t.start_w / 100.0) * u;
    }
    if el > 1e-9 && x > total - el {
        let u = ease_ramp((total - x) / el, t.end_ease);
        f *= t.end_w / 100.0 + (1.0 - t.end_w / 100.0) * u;
    }
    if w.amount > 0.0 {
        let wl = if w.cycles_units { total / w.cycles.max(0.01) } else { w.wavelength.max(0.1) };
        let th = std::f64::consts::TAU * d / wl + w.phase.to_radians();
        f *= 1.0 - w.amount / 100.0 * (0.5 - 0.5 * th.sin());
    }
    (spec.width * f / 2.0).max(0.0)
}

fn outline(spec: &StrokeSpec, line: &Line, a: f64, b: f64, whole_loop: bool) -> Vec<BezPath> {
    let samples: Vec<([f64; 2], [f64; 2], f64)> = if whole_loop { line.pts.iter().zip(&line.nrm).zip(&line.cum).map(|((p, n), s)| (*p, *n, *s)).collect() } else { line.span(a, b) };
    let half = |s: f64| half_at(spec, line.total, line.closed, s);
    let left: Vec<[f64; 2]> = samples.iter().map(|(p, n, s)| [p[0] + n[0] * half(*s), p[1] + n[1] * half(*s)]).collect();
    let right: Vec<[f64; 2]> = samples.iter().map(|(p, n, s)| [p[0] - n[0] * half(*s), p[1] - n[1] * half(*s)]).collect();
    if whole_loop {
        let mut l = left;
        l.pop();
        let mut r = right;
        r.pop();
        r.reverse();
        return vec![BezPath::polygon(&l, true), BezPath::polygon(&r, true)];
    }
    let cap = spec.cap;
    let cap_pts = |c: [f64; 2], n: [f64; 2], outward: f64, from: [f64; 2], hw: f64, out: &mut Vec<[f64; 2]>| {
        if hw <= 1e-9 {
            return;
        }
        match cap {
            1 => {
                let a0 = (from[1] - c[1]).atan2(from[0] - c[0]);
                for k in 1..12 {
                    let a = a0 - std::f64::consts::PI * k as f64 / 12.0;
                    out.push([c[0] + a.cos() * hw, c[1] + a.sin() * hw]);
                }
            }
            2 => {
                let d = [-n[1] * outward * hw, n[0] * outward * hw];
                let s = if outward > 0.0 { 1.0 } else { -1.0 };
                out.push([c[0] + n[0] * hw * s + d[0], c[1] + n[1] * hw * s + d[1]]);
                out.push([c[0] - n[0] * hw * s + d[0], c[1] - n[1] * hw * s + d[1]]);
            }
            _ => {}
        }
    };
    let last = samples.len() - 1;
    let mut poly = left.clone();
    cap_pts(samples[last].0, samples[last].1, 1.0, left[last], half(samples[last].2), &mut poly);
    poly.extend(right.iter().rev());
    cap_pts(samples[0].0, samples[0].1, -1.0, right[0], half(samples[0].2), &mut poly);
    vec![BezPath::polygon(&poly, true)]
}

fn ribbon(spec: &StrokeSpec, g: &AlongGrad, line: &Line, a: f64, b: f64, out: &mut Vec<(Option<[f32; 4]>, BezPath)>) {
    let samples = line.span(a, b);
    let half = |s: f64| half_at(spec, line.total, line.closed, s);
    let bands = if g.across { 48 } else { 1 };
    let col = |u: f64| {
        let c = g.map.color(&g.grad, u);
        Some([c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32])
    };
    for w in samples.windows(2) {
        let ((p0, n0, s0), (p1, n1, s1)) = (w[0], w[1]);
        let (h0, h1) = (half(s0), half(s1));
        let t = (s0 + s1) / 2.0 / line.total;
        let seg = [p1[0] - p0[0], p1[1] - p0[1]];
        let sl = seg[0].hypot(seg[1]).max(1e-9);
        let grow = |first: bool, last: bool| ([if first { 0.0 } else { seg[0] / sl * 0.6 }, if first { 0.0 } else { seg[1] / sl * 0.6 }], [if last { 0.0 } else { seg[0] / sl * 0.6 }, if last { 0.0 } else { seg[1] / sl * 0.6 }]);
        let (g0, g1) = grow((s0 - a).abs() < 1e-9, (s1 - b).abs() < 1e-9);
        let (q0, q1) = ([p0[0] - g0[0], p0[1] - g0[1]], [p1[0] + g1[0], p1[1] + g1[1]]);
        for k in 0..bands {
            let pad = |h: f64| if bands > 1 { 0.6 / h.max(1e-9) } else { 0.0 };
            let edge = |k: usize| -1.0 + 2.0 * k as f64 / bands as f64;
            let q = |p: [f64; 2], n: [f64; 2], h: f64, s: f64| [p[0] + n[0] * h * s, p[1] + n[1] * h * s];
            let lo = |h: f64| edge(k) - if k > 0 { pad(h) } else { 0.0 };
            let hi = |h: f64| edge(k + 1) + if k + 1 < bands { pad(h) } else { 0.0 };
            let quad = [q(q0, n0, h0, lo(h0)), q(q1, n1, h1, lo(h1)), q(q1, n1, h1, hi(h1)), q(q0, n0, h0, hi(h0))];
            let u = if g.across { (k as f64 + 0.5) / bands as f64 } else { t };
            out.push((col(u), BezPath::polygon(&quad, true)));
        }
    }
}

/// The filled outline of one stroked centre line: the taper, width profile, offsets, wave and dashes, all measured along the whole path. A plain stroke's pieces carry no colour (they take the stroke's paint); a gradient along or across the stroke gives each piece its colour.
pub fn shaped(path: &BezPath, spec: &StrokeSpec) -> Vec<(Option<[f32; 4]>, BezPath)> {
    let Some(line) = Line::of(path) else { return vec![] };
    let ranges = dash_ranges(line.total, &spec.dashes, spec.dash_offset);
    let whole = ranges.len() == 1 && ranges[0].0 <= 1e-9 && ranges[0].1 >= line.total - 1e-9;
    let mut out = vec![];
    for (a, b) in ranges {
        match &spec.along {
            Some(g) => ribbon(spec, g, &line, a, b, &mut out),
            None => out.extend(outline(spec, &line, a, b, whole && line.closed).into_iter().map(|p| (None, p))),
        }
    }
    out
}
