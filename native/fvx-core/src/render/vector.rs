use tiny_skia::{FillRule, GradientStop, LineCap, LineJoin, Pixmap, Point, Shader, SpreadMode, Stroke, StrokeDash, Transform};

use super::image::Img;
use crate::geom::Mat3;
use crate::model::path::{BezPath, skia_path, union_bounds};
use crate::model::Gradient;

#[derive(Clone, Debug)]
pub enum Paint {
    Solid([f32; 4]),
    Linear { start: [f64; 2], end: [f64; 2], grad: Gradient },
    Radial { center: [f64; 2], edge: [f64; 2], grad: Gradient },
    Mesh { rect: [f64; 4], cols: usize, rows: usize, colors: Vec<[f32; 4]> },
    Along { mesh: std::sync::Arc<super::shapeops::ParamMesh>, lut: std::sync::Arc<Vec<[f32; 4]>> },
}

fn along_pixmap(mesh: &super::shapeops::ParamMesh, lut: &[[f32; 4]], full: &Mat3, w: usize, h: usize, opacity: f32) -> Option<(Pixmap, i64, i64)> {
    if mesh.tris.is_empty() || lut.is_empty() {
        return None;
    }
    let dv: Vec<[f64; 2]> = mesh.verts.iter().map(|v| full.apply(v[0], v[1])).collect();
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in &dv {
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    let x0 = (b[0].floor() as i64 - 2).max(0);
    let y0 = (b[1].floor() as i64 - 2).max(0);
    let x1 = (b[2].ceil() as i64 + 2).min(w as i64);
    let y1 = (b[3].ceil() as i64 + 2).min(h as i64);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (fw, fh) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut acc = vec![[0.0f32; 2]; fw * fh];
    let edge = |a: [f64; 2], b: [f64; 2], p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let len = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
    for t in &mesh.tris {
        let [a, bb, c] = t.map(|i| {
            let p = dv[i as usize];
            [p[0] - x0 as f64, p[1] - y0 as f64]
        });
        let [va, vb, vc] = t.map(|i| mesh.vals[i as usize]);
        let area = edge(a, bb, c);
        if area.abs() < 1e-12 {
            continue;
        }
        let tx0 = a[0].min(bb[0]).min(c[0]).floor().max(0.0) as usize;
        let ty0 = a[1].min(bb[1]).min(c[1]).floor().max(0.0) as usize;
        let tx1 = (a[0].max(bb[0]).max(c[0]).ceil().max(0.0) as usize).min(fw);
        let ty1 = (a[1].max(bb[1]).max(c[1]).ceil().max(0.0) as usize).min(fh);
        let alt = [area.abs() / len(bb, c), area.abs() / len(c, a), area.abs() / len(a, bb)];
        for y in ty0..ty1 {
            for x in tx0..tx1 {
                let p = [x as f64 + 0.5, y as f64 + 0.5];
                let w0 = edge(bb, c, p) / area;
                let w1 = edge(c, a, p) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-6 && w1 >= -1e-6 && w2 >= -1e-6 {
                    let inside = (w0 * alt[0]).min(w1 * alt[1]).min(w2 * alt[2]);
                    let k = (inside / 6.0).clamp(1e-3, 1.0) as f32;
                    let cell = &mut acc[y * fw + x];
                    cell[0] += k * (w0 * va as f64 + w1 * vb as f64 + w2 * vc as f64) as f32;
                    cell[1] += k;
                }
            }
        }
    }
    let mut val: Vec<f32> = acc.iter().map(|c| if c[1] > 0.0 { c[0] / c[1] } else { f32::NAN }).collect();
    let reach = u32::MAX - 1;
    let mut dist = vec![u32::MAX; fw * fh];
    let mut queue = std::collections::VecDeque::new();
    for (i, v) in val.iter().enumerate() {
        if !v.is_nan() {
            dist[i] = 0;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        if dist[i] >= reach {
            continue;
        }
        let (x, y) = (i % fw, i / fw);
        for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
            let (nx, ny) = (x as i64 + dx, y as i64 + dy);
            if nx < 0 || ny < 0 || nx >= fw as i64 || ny >= fh as i64 {
                continue;
            }
            let j = ny as usize * fw + nx as usize;
            if dist[j] == u32::MAX {
                dist[j] = dist[i] + 1;
                val[j] = val[i];
                queue.push_back(j);
            }
        }
    }
    let mut pm = Pixmap::new(fw as u32, fh as u32)?;
    let n = lut.len() - 1;
    for (px, v) in pm.pixels_mut().iter_mut().zip(&val) {
        if v.is_nan() {
            continue;
        }
        let f = v.clamp(0.0, 1.0) * n as f32;
        let i = (f.floor() as usize).min(n.saturating_sub(1));
        let k = if n == 0 { 0.0 } else { f - i as f32 };
        let (c0, c1) = (lut[i], lut[(i + 1).min(n)]);
        let c = [0, 1, 2, 3].map(|j| (c0[j] + (c1[j] - c0[j]) * k).clamp(0.0, 1.0));
        let a = (c[3] * opacity).clamp(0.0, 1.0);
        let ab = (a * 255.0 + 0.5) as u8;
        let q = |v: f32| ((v * a * 255.0 + 0.5) as u8).min(ab);
        if let Some(p) = tiny_skia::PremultipliedColorU8::from_rgba(q(c[0]), q(c[1]), q(c[2]), ab) {
            *px = p;
        }
    }
    Some((pm, x0, y0))
}

fn mesh_pixmap(cols: usize, rows: usize, colors: &[[f32; 4]], opacity: f32) -> Option<Pixmap> {
    let mut pm = Pixmap::new(cols as u32, rows as u32)?;
    for (i, px) in pm.pixels_mut().iter_mut().enumerate() {
        let c = colors.get(i).copied().unwrap_or([0.0; 4]);
        let a = (c[3] * opacity).clamp(0.0, 1.0);
        let q = |v: f32| (v.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u8;
        *px = tiny_skia::PremultipliedColorU8::from_rgba(q(c[0]), q(c[1]), q(c[2]), (a * 255.0 + 0.5) as u8)?;
    }
    Some(pm)
}

#[derive(Clone, Debug)]
pub enum OpKind {
    Fill { even_odd: bool },
    Stroke { width: f64, cap: u32, join: u32, miter: f64, dash: Vec<f64>, dash_offset: f64 },
    Shaped(std::sync::Arc<super::shapeops::StrokeSpec>),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SurfMat {
    pub color: Option<[f32; 4]>,
    pub ambient: Option<f32>,
    pub diffuse: Option<f32>,
    pub spec: Option<f32>,
    pub shininess: Option<f32>,
    pub metal: Option<f32>,
    pub reflection: Option<f32>,
    pub sharpness: Option<f32>,
    pub refl_rolloff: Option<f32>,
    pub transparency: Option<f32>,
    pub trans_rolloff: Option<f32>,
    pub ior: Option<f32>,
}

pub type Surfaces = [Option<SurfMat>; 4];

#[derive(Clone, Debug)]
pub struct DrawOp {
    pub paths: Vec<BezPath>,
    pub paint: Paint,
    pub opacity: f32,
    pub kind: OpKind,
    pub transform: Mat3,
    pub surf: Option<std::sync::Arc<Surfaces>>,
}

impl DrawOp {
    pub fn bounds(&self) -> Option<[f64; 4]> {
        let mut b = None;
        for p in &self.paths {
            b = union_bounds(b, p.transformed(&self.transform).bounds());
        }
        let b = b?;
        let pad = match &self.kind {
            OpKind::Stroke { width, join, miter, .. } => {
                let s = self.transform.max_scale();
                width * s * if *join == 0 { miter.max(1.0) } else { 1.0 } / 2.0 + 1.0
            }
            OpKind::Shaped(spec) => spec.width * self.transform.max_scale() * if spec.join == 0 { spec.miter.max(1.0) } else { 1.0 } + 1.0,
            _ => 1.0,
        };
        Some([b[0] - pad, b[1] - pad, b[2] + pad, b[3] + pad])
    }
}

pub fn ops_bounds(ops: &[DrawOp]) -> Option<[f64; 4]> {
    ops.iter().fold(None, |acc, o| union_bounds(acc, o.bounds()))
}

fn stops(g: &Gradient, opacity: f32) -> Vec<GradientStop> {
    g.stops
        .iter()
        .map(|s| GradientStop::new(s.pos.clamp(0.0, 1.0) as f32, tiny_skia::Color::from_rgba(s.color[0].clamp(0.0, 1.0) as f32, s.color[1].clamp(0.0, 1.0) as f32, s.color[2].clamp(0.0, 1.0) as f32, (s.color[3].clamp(0.0, 1.0) as f32 * opacity).clamp(0.0, 1.0)).unwrap_or(tiny_skia::Color::BLACK)))
        .collect()
}

fn shader(p: &Paint, opacity: f32, local: Transform) -> Option<Shader<'static>> {
    Some(match p {
        Paint::Solid(c) => {
            let a = (c[3] * opacity).clamp(0.0, 1.0);
            Shader::SolidColor(tiny_skia::Color::from_rgba(c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0), a)?)
        }
        Paint::Linear { start, end, grad } => {
            let (s, e) = (Point::from_xy(start[0] as f32, start[1] as f32), Point::from_xy(end[0] as f32, end[1] as f32));
            if (start[0] - end[0]).abs() < 1e-6 && (start[1] - end[1]).abs() < 1e-6 {
                let c = grad.sample(1.0);
                return shader(&Paint::Solid([c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32]), opacity, local);
            }
            tiny_skia::LinearGradient::new(s, e, stops(grad, opacity), SpreadMode::Pad, local)?
        }
        Paint::Radial { center, edge, grad } => {
            let r = (edge[0] - center[0]).hypot(edge[1] - center[1]).max(0.01) as f32;
            let c = Point::from_xy(center[0] as f32, center[1] as f32);
            tiny_skia::RadialGradient::new(c, 0.0, c, r, stops(grad, opacity), SpreadMode::Pad, local)?
        }
        Paint::Mesh { colors, .. } => {
            let c = colors.first().copied().unwrap_or([0.0; 4]);
            return shader(&Paint::Solid(c), opacity, local);
        }
        Paint::Along { lut, .. } => {
            let c = lut.first().copied().unwrap_or([0.0; 4]);
            return shader(&Paint::Solid(c), opacity, local);
        }
    })
}

pub fn rasterize(ops: &[DrawOp], m: &Mat3, w: usize, h: usize, x0: i64, y0: i64) -> Option<Img> {
    if w == 0 || h == 0 || ops.is_empty() {
        return None;
    }
    let mut pm = Pixmap::new(w as u32, h as u32)?;
    let base = Mat3::translate(-(x0 as f64), -(y0 as f64)) * *m;
    for op in ops {
        if op.opacity <= 0.0 {
            continue;
        }
        let full = base * op.transform;
        let (path, tr, wscale) = if full.is_affine() {
            let Some(path) = skia_path(&op.paths) else { continue };
            (path, full.to_skia(), 1.0)
        } else {
            let Some((flat, k)) = projected(&op.paths, &full) else { continue };
            let Some(path) = skia_path(&flat) else { continue };
            (path, Transform::identity(), k)
        };
        let mut paint = tiny_skia::Paint::default();
        paint.anti_alias = true;
        let mesh = match &op.paint {
            Paint::Mesh { rect, cols, rows, colors } if *cols >= 2 && *rows >= 2 => mesh_pixmap(*cols, *rows, colors, op.opacity).map(|pm| (pm, *rect, *cols, *rows)),
            _ => None,
        };
        let along = match &op.paint {
            Paint::Along { mesh, lut } => along_pixmap(mesh, lut, &full, w, h, op.opacity),
            _ => None,
        };
        if let Some((pm, ax, ay)) = &along {
            let Some(inv) = tr.invert() else { continue };
            paint.shader = tiny_skia::Pattern::new(pm.as_ref(), SpreadMode::Pad, tiny_skia::FilterQuality::Bilinear, 1.0, inv.pre_concat(Transform::from_translate(*ax as f32, *ay as f32)));
        } else if let Some((pm, r, cols, rows)) = &mesh {
            let (sx, sy) = (((r[2] - r[0]) / (*cols as f64 - 1.0)) as f32, ((r[3] - r[1]) / (*rows as f64 - 1.0)) as f32);
            let local = Transform::from_row(sx, 0.0, 0.0, sy, r[0] as f32 - 0.5 * sx, r[1] as f32 - 0.5 * sy);
            paint.shader = tiny_skia::Pattern::new(pm.as_ref(), SpreadMode::Pad, tiny_skia::FilterQuality::Bilinear, 1.0, local);
        } else {
            let Some(sh) = shader(&op.paint, op.opacity, Transform::identity()) else { continue };
            paint.shader = sh;
        }
        match &op.kind {
            OpKind::Fill { even_odd } => {
                pm.fill_path(&path, &paint, if *even_odd { FillRule::EvenOdd } else { FillRule::Winding }, tr, None);
            }
            OpKind::Stroke { width, cap, join, miter, dash, dash_offset } => {
                if *width <= 0.0 {
                    continue;
                }
                let stroke = Stroke {
                    width: (*width * wscale) as f32,
                    miter_limit: miter.max(1.0) as f32,
                    line_cap: match cap {
                        1 => LineCap::Round,
                        2 => LineCap::Square,
                        _ => LineCap::Butt,
                    },
                    line_join: match join {
                        1 => LineJoin::Round,
                        2 => LineJoin::Bevel,
                        _ => LineJoin::Miter,
                    },
                    dash: if dash.len() >= 2 && dash.iter().any(|d| *d > 0.0) { StrokeDash::new(dash.iter().map(|d| d.max(0.01) as f32).collect(), *dash_offset as f32) } else { None },
                };
                pm.stroke_path(&path, &paint, &stroke, tr, None);
            }
            OpKind::Shaped(_) => {}
        }
    }
    Some(Img::from_pixmap(&pm))
}

pub fn projected(paths: &[BezPath], m: &Mat3) -> Option<(Vec<BezPath>, f64)> {
    let b = paths.iter().fold(None, |acc, p| union_bounds(acc, p.bounds()))?;
    let c = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
    let p0 = m.apply(c[0], c[1]);
    let px = m.apply(c[0] + 1.0, c[1]);
    let py = m.apply(c[0], c[1] + 1.0);
    let k = (((px[0] - p0[0]) * (py[1] - p0[1]) - (px[1] - p0[1]) * (py[0] - p0[0])).abs()).sqrt().max(1e-6);
    let wr = &m.0[2];
    let mut out = vec![];
    for p in paths {
        let pts = p.flatten(0.35 / k);
        if pts.iter().any(|q| wr[0] * q[0] + wr[1] * q[1] + wr[2] <= 1e-9) {
            continue;
        }
        let tp: Vec<[f64; 2]> = pts.iter().map(|q| m.apply(q[0], q[1])).collect();
        out.push(BezPath::polygon(&tp, p.closed));
    }
    if out.is_empty() { None } else { Some((out, k)) }
}

pub fn coverage(paths: &[BezPath], m: &Mat3, w: usize, h: usize, x0: i64, y0: i64, even_odd: bool, stroke: f64) -> Vec<f32> {
    let mut out = vec![0.0f32; w * h];
    if w == 0 || h == 0 {
        return out;
    }
    let Some(mut pm) = Pixmap::new(w as u32, h as u32) else { return out };
    let full = Mat3::translate(-(x0 as f64), -(y0 as f64)) * *m;
    let (path, tr) = if full.is_affine() {
        let Some(path) = skia_path(paths) else { return out };
        (path, full.to_skia())
    } else {
        let Some((flat, _)) = projected(paths, &full) else { return out };
        let Some(path) = skia_path(&flat) else { return out };
        (path, Transform::identity())
    };
    let mut paint = tiny_skia::Paint::default();
    paint.anti_alias = true;
    paint.shader = Shader::SolidColor(tiny_skia::Color::WHITE);
    if stroke > 0.0 {
        let s = Stroke { width: stroke as f32, line_join: LineJoin::Round, line_cap: LineCap::Round, ..Stroke::default() };
        pm.stroke_path(&path, &paint, &s, tr, None);
    } else {
        pm.fill_path(&path, &paint, if even_odd { FillRule::EvenOdd } else { FillRule::Winding }, tr, None);
    }
    for (o, px) in out.iter_mut().zip(pm.data().chunks_exact(4)) {
        *o = px[3] as f32 / 255.0;
    }
    out
}
