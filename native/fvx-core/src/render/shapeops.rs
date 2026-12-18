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
    pub join: u32,
    pub miter: f64,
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
    corners: Vec<usize>,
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
        let mut corners = vec![0];
        for w in coarse.windows(2) {
            let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / 3.0).ceil().max(1.0) as usize;
            for k in 1..=n {
                let u = k as f64 / n as f64;
                pts.push([w[0][0] + (w[1][0] - w[0][0]) * u, w[0][1] + (w[1][1] - w[0][1]) * u]);
            }
            corners.push(pts.len() - 1);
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
        Some(Line { pts, nrm, cum, total, closed, corners })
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

fn piece(mut v: Vec<[f64; 2]>, out: &mut Vec<BezPath>) {
    if v.len() < 3 {
        return;
    }
    let mut area = 0.0;
    for i in 0..v.len() {
        let (p, q) = (v[i], v[(i + 1) % v.len()]);
        area += p[0] * q[1] - q[0] * p[1];
    }
    if area.abs() < 1e-12 {
        return;
    }
    if area < 0.0 {
        v.reverse();
    }
    out.push(BezPath::polygon(&v, true));
}

fn unit(d: [f64; 2]) -> Option<[f64; 2]> {
    let l = d[0].hypot(d[1]);
    (l > 1e-9).then(|| [d[0] / l, d[1] / l])
}

fn arc_to(c: [f64; 2], from: [f64; 2], sweep: f64, r: f64, out: &mut Vec<[f64; 2]>) {
    let step = 2.0 * (1.0 - 0.15 / r.max(0.15)).clamp(-1.0, 1.0).acos();
    let n = ((sweep.abs() / step.max(1e-3)).ceil() as usize).clamp(1, 128);
    let a0 = from[1].atan2(from[0]);
    for k in 1..n {
        let a = a0 + sweep * k as f64 / n as f64;
        out.push([c[0] + a.cos() * r, c[1] + a.sin() * r]);
    }
}

fn turn(t0: [f64; 2], t1: [f64; 2]) -> (f64, f64) {
    let ang = (t0[0] * t1[1] - t0[1] * t1[0]).atan2(t0[0] * t1[0] + t0[1] * t1[1]);
    let side = if t1[0] * t0[1] - t1[1] * t0[0] > 0.0 { -1.0 } else { 1.0 };
    (ang, side)
}

fn off(c: [f64; 2], t: [f64; 2], d: f64) -> [f64; 2] {
    [c[0] + d * t[1], c[1] - d * t[0]]
}

fn miter_tip(c: [f64; 2], t0: [f64; 2], t1: [f64; 2], d: f64, ang: f64, miter: f64) -> Option<[f64; 2]> {
    let (n0, n1) = ([t0[1], -t0[0]], [t1[1], -t1[0]]);
    let k = 1.0 + n0[0] * n1[0] + n0[1] * n1[1];
    (k > 1e-9 && 1.0 / (ang.abs() / 2.0).cos() <= miter.max(1.0)).then(|| [c[0] + d * (n0[0] + n1[0]) / k, c[1] + d * (n0[1] + n1[1]) / k])
}

fn join_piece(c: [f64; 2], t0: [f64; 2], t1: [f64; 2], h: f64, join: u32, miter: f64, out: &mut Vec<BezPath>) {
    if h <= 1e-9 {
        return;
    }
    let (ang, s) = turn(t0, t1);
    if ang.abs() < 1e-6 {
        return;
    }
    let mut v = vec![c, off(c, t0, s * h)];
    match join {
        1 => arc_to(c, [s * t0[1], -s * t0[0]], ang, h, &mut v),
        2 => {}
        _ => v.extend(miter_tip(c, t0, t1, s * h, ang, miter)),
    }
    v.push(off(c, t1, s * h));
    piece(v, out);
}

fn cap_piece(c: [f64; 2], t: [f64; 2], h: f64, cap: u32, out: &mut Vec<BezPath>) {
    if h <= 1e-9 {
        return;
    }
    let (l, r) = (off(c, t, h), off(c, t, -h));
    match cap {
        1 => {
            let mut v = vec![l];
            arc_to(c, [t[1], -t[0]], std::f64::consts::PI, h, &mut v);
            v.push(r);
            piece(v, out);
        }
        2 => piece(vec![l, [l[0] + t[0] * h, l[1] + t[1] * h], [r[0] + t[0] * h, r[1] + t[1] * h], r], out),
        _ => {}
    }
}

fn outline(spec: &StrokeSpec, line: &Line, a: f64, b: f64, whole_loop: bool, out: &mut Vec<BezPath>) {
    let half = |s: f64| half_at(spec, line.total, line.closed, s);
    let mut pts: Vec<([f64; 2], f64)> = vec![];
    for (p, _, s) in line.span(a, b) {
        if pts.last().is_none_or(|q| (q.0[0] - p[0]).hypot(q.0[1] - p[1]) > 1e-9) {
            pts.push((p, s));
        }
    }
    let tans: Vec<[f64; 2]> = pts.windows(2).map(|w| unit([w[1].0[0] - w[0].0[0], w[1].0[1] - w[0].0[1]]).unwrap_or([1.0, 0.0])).collect();
    if tans.is_empty() {
        return;
    }
    for (i, w) in pts.windows(2).enumerate() {
        let t = tans[i];
        let (h0, h1) = (half(w[0].1), half(w[1].1));
        if h0.max(h1) <= 1e-9 {
            continue;
        }
        piece(vec![off(w[0].0, t, h0), off(w[1].0, t, h1), off(w[1].0, t, -h1), off(w[0].0, t, -h0)], out);
    }
    for i in 1..tans.len() {
        join_piece(pts[i].0, tans[i - 1], tans[i], half(pts[i].1), spec.join, spec.miter, out);
    }
    let last = tans.len() - 1;
    if whole_loop {
        join_piece(pts[0].0, tans[last], tans[0], half(pts[0].1), spec.join, spec.miter, out);
    } else {
        cap_piece(pts[0].0, [-tans[0][0], -tans[0][1]], half(pts[0].1), spec.cap, out);
        let (p, s) = pts[pts.len() - 1];
        cap_piece(p, tans[last], half(s), spec.cap, out);
    }
}

pub type AlongQuad = ([[f64; 2]; 4], [f32; 4]);

#[derive(Clone, Debug, Default)]
pub struct AlongField {
    pub quads: Vec<AlongQuad>,
}

struct Rung {
    pt: [f64; 2],
    first: usize,
    last: usize,
}

fn cross2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// The colour coordinate of a gradient along or across a stroke as quads that tile the stroke once, for `vector::along_pixmap`. On each side every vertex has a rung from the centre line to its miter point, on the corner's bisector; neighbouring segments share that rung, so the value is the same on both sides of it. A segment too short for the width reverses its offset edge; its two rungs then merge into one at the crossing of the neighbouring offset lines (repeatedly, so a run of short segments or a tight curve collapses to one point), so the quads never fold or overlap.
pub fn along_quads(path: &BezPath, spec: &StrokeSpec, across: bool, field: &mut AlongField) {
    let Some(line) = Line::of(path) else { return };
    let total = line.total;
    let half = |s: f64| half_at(spec, total, line.closed, s).max(1e-3);
    let big = line.cum.iter().map(|s| half_at(spec, total, line.closed, *s)).fold(0.0, f64::max) + 2.0;
    let mut p: Vec<[f64; 2]> = vec![];
    let mut s: Vec<f64> = vec![];
    for &i in &line.corners {
        let q = line.pts[i];
        if p.last().is_none_or(|r| (r[0] - q[0]).hypot(r[1] - q[1]) > 1e-9) {
            p.push(q);
            s.push(line.cum[i]);
        }
    }
    let closed = line.closed && p.len() > 3;
    if closed {
        p.pop();
        s.pop();
    }
    let n = p.len();
    if n < 2 {
        return;
    }
    let m = if closed { n } else { n - 1 };
    let t: Vec<[f64; 2]> = (0..m).map(|j| unit([p[(j + 1) % n][0] - p[j][0], p[(j + 1) % n][1] - p[j][1]]).unwrap_or([1.0, 0.0])).collect();
    let nr: Vec<[f64; 2]> = t.iter().map(|d| [d[1], -d[0]]).collect();
    let val = |sv: f64, lat: f64| (if across { 0.5 + 0.5 * lat / half(sv) } else { sv / total }) as f32;
    const CAP: f64 = 16.0;
    for sg in [1.0, -1.0] {
        let mut rungs: Vec<Rung> = (0..n)
            .map(|i| {
                let v = if !closed && i == 0 {
                    nr[0]
                } else if !closed && i == n - 1 {
                    nr[m - 1]
                } else {
                    let (n0, n1) = (nr[(i + m - 1) % m], nr[i % m]);
                    let k = (1.0 + n0[0] * n1[0] + n0[1] * n1[1]).max(1e-12);
                    let v = [(n0[0] + n1[0]) / k, (n0[1] + n1[1]) / k];
                    let l = v[0].hypot(v[1]);
                    if l < 1e-9 {
                        let d = t[(i + m - 1) % m];
                        [d[0] * CAP * sg, d[1] * CAP * sg]
                    } else if l > CAP {
                        [v[0] / l * CAP, v[1] / l * CAP]
                    } else {
                        v
                    }
                };
                Rung { pt: [p[i][0] + sg * big * v[0], p[i][1] + sg * big * v[1]], first: i, last: i }
            })
            .collect();
        let edge_pt = |j: usize| [p[j][0] + sg * big * nr[j][0], p[j][1] + sg * big * nr[j][1]];
        let mut a = 0;
        let mut guard = 0;
        while a + 1 < rungs.len() && guard < 1_000_000 {
            guard += 1;
            let j = rungs[a].last;
            let d = [rungs[a + 1].pt[0] - rungs[a].pt[0], rungs[a + 1].pt[1] - rungs[a].pt[1]];
            if d[0] * t[j][0] + d[1] * t[j][1] > 1e-9 {
                a += 1;
                continue;
            }
            let (f, l) = (rungs[a].first, rungs[a + 1].last);
            let mid = [(rungs[a].pt[0] + rungs[a + 1].pt[0]) / 2.0, (rungs[a].pt[1] + rungs[a + 1].pt[1]) / 2.0];
            let prev = (f > 0).then(|| f - 1);
            let next = (l < m).then_some(l);
            let x = match (prev, next) {
                (Some(j1), Some(j2)) => {
                    let (p1, p2) = (edge_pt(j1), edge_pt(j2));
                    let den = cross2(t[j1], t[j2]);
                    if den.abs() < 1e-9 {
                        mid
                    } else {
                        let k = cross2([p2[0] - p1[0], p2[1] - p1[1]], t[j2]) / den;
                        [p1[0] + t[j1][0] * k, p1[1] + t[j1][1] * k]
                    }
                }
                (None, Some(j2)) => [p[f][0] + sg * big * nr[j2][0], p[f][1] + sg * big * nr[j2][1]],
                (Some(j1), None) => [p[l][0] + sg * big * nr[j1][0], p[l][1] + sg * big * nr[j1][1]],
                (None, None) => mid,
            };
            let c = [(p[f][0] + p[l][0]) / 2.0, (p[f][1] + p[l][1]) / 2.0];
            let dx = [x[0] - c[0], x[1] - c[1]];
            let dl = dx[0].hypot(dx[1]);
            let x = if dl > CAP * big { [c[0] + dx[0] / dl * CAP * big, c[1] + dx[1] / dl * CAP * big] } else { x };
            rungs[a] = Rung { pt: x, first: f, last: l };
            rungs.remove(a + 1);
            a = a.saturating_sub(1);
        }
        let mut owner = vec![0; n];
        for (k, r) in rungs.iter().enumerate() {
            for o in owner.iter_mut().take(r.last + 1).skip(r.first) {
                *o = k;
            }
        }
        let rung_s = |k: usize, closing: bool| {
            let r = &rungs[k];
            let mean = (s[r.first] + s[r.last]) / 2.0;
            if closing && r.first == 0 { mean + total } else { mean }
        };
        for j in 0..m {
            let (i0, i1) = (j, (j + 1) % n);
            let closing = closed && j == m - 1;
            let (sa, sb) = (s[j], if closing { total } else { s[j + 1] });
            let (ra, rb) = (owner[i0], owner[i1]);
            let (san, sbn) = (rung_s(ra, false), rung_s(rb, closing));
            field.quads.push(([p[i0], p[i1], rungs[rb].pt, rungs[ra].pt], [val(sa, 0.0), val(sb, 0.0), val(sbn, sg * big), val(san, sg * big)]));
        }
        if !closed {
            let (t0, t1) = (t[0], t[m - 1]);
            let (r0, r1) = (owner[0], owner[n - 1]);
            let (o0, o1) = (rungs[r0].pt, rungs[r1].pt);
            let (s0, s1) = (rung_s(r0, false), rung_s(r1, false));
            let back = |q: [f64; 2]| [q[0] - t0[0] * big, q[1] - t0[1] * big];
            let ahead = |q: [f64; 2]| [q[0] + t1[0] * big, q[1] + t1[1] * big];
            field.quads.push(([back(p[0]), p[0], o0, back(o0)], [val(0.0, 0.0), val(0.0, 0.0), val(s0, sg * big), val(s0, sg * big)]));
            field.quads.push(([p[n - 1], ahead(p[n - 1]), ahead(o1), o1], [val(total, 0.0), val(total, 0.0), val(s1, sg * big), val(s1, sg * big)]));
        }
    }
}

/// The filled outline of one stroked centre line: the taper, width profile, offsets, wave and dashes, all measured along the whole path. Each segment, join and cap is one piece wound the same way, so one non-zero fill of all of them paints their union once, with no seams or doubled alpha where they meet.
pub fn shaped(path: &BezPath, spec: &StrokeSpec) -> Vec<BezPath> {
    let Some(line) = Line::of(path) else { return vec![] };
    let ranges = dash_ranges(line.total, &spec.dashes, spec.dash_offset);
    let whole = ranges.len() == 1 && ranges[0].0 <= 1e-9 && ranges[0].1 >= line.total - 1e-9;
    let mut out = vec![];
    for (a, b) in ranges {
        outline(spec, &line, a, b, whole && line.closed, &mut out);
    }
    out
}
