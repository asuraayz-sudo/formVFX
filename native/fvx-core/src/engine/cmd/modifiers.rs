use serde_json::{Value as Json, json};

use super::prop::locate;
use crate::engine::{Engine, Res, pb, pf, ps, pu};
use crate::eval::Eval;
use crate::model::key::{Key, same_time};
use crate::model::modifier::{MOD_KINDS, ModKind, Modifier, next_id, shape_audio};
use crate::model::{Prop, Value};

const RATE: u32 = 48_000;
const MAX_SECONDS: f64 = 1200.0;

fn kinds() -> String {
    MOD_KINDS.iter().map(|k| k.0).collect::<Vec<_>>().join(", ")
}

fn prop_mut<'a>(e: &'a mut Engine, cid: u64, lid: u64, uid: u64) -> Result<&'a mut Prop, String> {
    e.layer_mut(cid, lid)?.props.find_mut(uid).ok_or_else(|| "that is a group, not a property".to_string())
}

fn listing(pr: &Prop) -> Json {
    json!(pr.modifiers.iter().map(Modifier::to_json).collect::<Vec<_>>())
}

fn merge_params(m: &mut Modifier, p: &Json) {
    if let Some(obj) = p.get("params").and_then(Json::as_object) {
        for (k, v) in obj {
            m.params.insert(k.clone(), v.clone());
        }
    }
    if let Some(on) = pb(p, "enabled") {
        m.enabled = on;
    }
    if let Some(x) = pf(p, "influence") {
        m.influence = x.clamp(0.0, 100.0);
    }
    match p.get("dim") {
        Some(Json::Null) => m.dim = None,
        Some(v) => m.dim = v.as_u64().map(|x| x as usize),
        None => {}
    }
}

fn needs_analysis(m: &Modifier, p: &Json) -> bool {
    if m.kind != ModKind::Audio {
        return false;
    }
    m.raw.is_empty() || p.get("params").and_then(Json::as_object).is_some_and(|o| ["layer", "lowHz", "highHz"].iter().any(|k| o.contains_key(*k)))
}

fn analyse(e: &Engine, cid: u64, lid: u64, m: &mut Modifier) -> Result<(), String> {
    let comp = e.project.comp(cid).ok_or("no composition")?;
    let l = comp.layer(lid).ok_or("no layer")?;
    let src = m.params.get("layer").and_then(Json::as_u64);
    if let Some(s) = src {
        let sl = comp.layer(s).ok_or_else(|| format!("no layer {s} in this composition to listen to"))?;
        if !crate::render::audio::layer_makes_sound(sl) {
            return Err(format!("{} has no audio", sl.name));
        }
    } else if !crate::render::audio::comp_has_audio(&e.project, cid) {
        return Err("this composition has no audio: add an audio layer, or pick one with params.layer".into());
    }
    let fps = comp.frame_rate.max(1.0);
    let hop_rate = (fps * 2.0).clamp(48.0, 240.0);
    let hop = (RATE as f64 / hop_rate).round().max(1.0) as usize;
    let secs = comp.duration.clamp(0.0, MAX_SECONDS);
    let hops = (secs * hop_rate).ceil().max(1.0) as usize;
    let frames = hops * hop;
    let buf = match src {
        Some(s) => crate::render::audio::mix_layer(&e.project, &e.media, cid, s, 0.0, frames, RATE),
        None => crate::render::audio::mix_comp(&e.project, &e.media, cid, 0.0, frames, RATE),
    };
    let lo = m.f("lowHz", 20.0).clamp(10.0, RATE as f64 / 2.0 - 2.0);
    let hi = m.f("highHz", 200.0).clamp(lo + 1.0, RATE as f64 / 2.0 - 1.0);
    let win = (hop * 2).next_power_of_two().max(512);
    let mut raw = Vec::with_capacity(hops);
    for h in 0..hops {
        let c = h * hop + hop / 2;
        let a = c.saturating_sub(win / 2);
        let mono: Vec<f64> = (0..win)
            .map(|j| {
                let i = (a + j) * 2;
                let s = if i + 1 < buf.len() { (buf[i] as f64 + buf[i + 1] as f64) * 0.5 } else { 0.0 };
                s * (0.5 - 0.5 * (2.0 * std::f64::consts::PI * j as f64 / win as f64).cos())
            })
            .collect();
        let spec = super::keytools::magnitudes(&mono);
        let bin = RATE as f64 / (spec.len() * 2) as f64;
        let (i0, i1) = ((lo / bin).floor() as usize, ((hi / bin).ceil() as usize).min(spec.len().saturating_sub(1)));
        let band = spec.get(i0..=i1.max(i0)).unwrap_or(&[]);
        let energy = if band.is_empty() { 0.0 } else { (band.iter().map(|x| x * x).sum::<f64>() / band.len() as f64).sqrt() };
        raw.push(energy);
    }
    let mut sorted = raw.clone();
    sorted.sort_by(f64::total_cmp);
    let top = sorted.get((sorted.len() as f64 * 0.98) as usize).copied().unwrap_or(0.0).max(sorted.last().copied().unwrap_or(0.0) * 0.5).max(1e-9);
    m.raw = raw.iter().map(|x| (x / top).min(1.5) as f32).collect();
    let s = if l.stretch.abs() < 1e-9 { 100.0 } else { l.stretch.abs() };
    m.rate = hop_rate * s / 100.0;
    m.start = l.layer_time(0.0);
    shape_audio(m);
    Ok(())
}

fn prepare(e: &Engine, cid: u64, lid: u64, uid: u64, m: &mut Modifier, p: &Json, fresh: bool) -> Result<(), String> {
    if needs_analysis(m, p) {
        analyse(e, cid, lid, m)?;
    } else if m.kind == ModKind::Audio {
        shape_audio(m);
    }
    if fresh && m.kind == ModKind::Envelope {
        let l = e.layer_ref(cid, lid)?;
        let pr = l.props.find(uid).ok_or("no property")?;
        let given = p.get("params").and_then(Json::as_object);
        if !given.is_some_and(|o| o.contains_key("reference")) {
            let first = pr.keys.first().map(|k| k.value.components()).unwrap_or_else(|| pr.value.components());
            m.params.insert("reference".into(), json!(first.get(m.dim.unwrap_or(0)).copied().unwrap_or(0.0)));
        }
        if !given.is_some_and(|o| o.contains_key("points")) {
            let (a, b) = match (pr.keys.first(), pr.keys.last()) {
                (Some(a), Some(b)) if b.time > a.time => (a.time, b.time),
                _ => (l.layer_time(l.in_point), l.layer_time(l.out_point)),
            };
            m.params.insert("points".into(), json!([[a, 1.0], [b, 1.0]]));
        }
    }
    Ok(())
}

pub fn add(e: &mut Engine, p: &Json) -> Res {
    let kind_s = ps(p, "kind").ok_or_else(|| format!("pass `kind`: {}", kinds()))?;
    let kind = ModKind::parse(kind_s).ok_or_else(|| format!("unknown modifier {kind_s}: {}", kinds()))?;
    let (cid, lid, uid) = locate(e, p)?;
    let pr = super::prop::prop_of(e, cid, lid, uid)?;
    if !pr.value.is_numeric() {
        return Err(format!("{} is not a number, a point or a colour, so modifiers do not apply to it", pr.name));
    }
    if kind == ModKind::Cycles && pr.modifiers.iter().any(|m| m.kind == ModKind::Cycles) {
        return Err(format!("{} already has a Cycles modifier; change that one", pr.name));
    }
    let mut m = Modifier::new(next_id(&pr.modifiers), kind);
    merge_params(&mut m, p);
    prepare(e, cid, lid, uid, &mut m, p, true)?;
    let id = m.id;
    let pr = prop_mut(e, cid, lid, uid)?;
    match kind {
        ModKind::Cycles => pr.modifiers.insert(0, m),
        _ => pr.modifiers.push(m),
    }
    let list = listing(pr);
    let name = pr.name.clone();
    e.set_label(&format!("Add {} Modifier", kind.label()));
    Ok(json!({"id": id, "prop": uid, "name": name, "modifiers": list}))
}

fn index_of(pr: &Prop, p: &Json) -> Result<usize, String> {
    let id = pu(p, "id").ok_or("pass the modifier's `id`")?;
    pr.modifiers.iter().position(|m| m.id == id).ok_or_else(|| format!("{} has no modifier {id}", pr.name))
}

pub fn set(e: &mut Engine, p: &Json) -> Res {
    let (cid, lid, uid) = locate(e, p)?;
    let pr = super::prop::prop_of(e, cid, lid, uid)?;
    let i = index_of(pr, p)?;
    let mut m = pr.modifiers[i].clone();
    merge_params(&mut m, p);
    prepare(e, cid, lid, uid, &mut m, p, false)?;
    let label = format!("Edit {} Modifier", m.kind.label());
    let pr = prop_mut(e, cid, lid, uid)?;
    pr.modifiers[i] = m;
    let list = listing(pr);
    e.set_label(&label);
    Ok(json!({"modifiers": list}))
}

pub fn remove(e: &mut Engine, p: &Json) -> Res {
    let (cid, lid, uid) = locate(e, p)?;
    let pr = prop_mut(e, cid, lid, uid)?;
    let i = index_of(pr, p)?;
    let m = pr.modifiers.remove(i);
    let list = listing(pr);
    e.set_label(&format!("Remove {} Modifier", m.kind.label()));
    Ok(json!({"modifiers": list}))
}

pub fn move_to(e: &mut Engine, p: &Json) -> Res {
    let (cid, lid, uid) = locate(e, p)?;
    let pr = prop_mut(e, cid, lid, uid)?;
    let i = index_of(pr, p)?;
    let to = pu(p, "index").ok_or("pass `index` (0-based place in the stack)")? as usize;
    let m = pr.modifiers.remove(i);
    let to = to.min(pr.modifiers.len());
    pr.modifiers.insert(to, m);
    let list = listing(pr);
    e.set_label("Reorder Modifiers");
    Ok(json!({"modifiers": list}))
}

pub fn list(e: &mut Engine, p: &Json) -> Res {
    let (cid, lid, uid) = locate(e, p)?;
    let pr = super::prop::prop_of(e, cid, lid, uid)?;
    Ok(json!({"prop": uid, "name": pr.name, "modifiers": listing(pr), "kinds": MOD_KINDS.iter().map(|k| json!({"kind": k.0, "label": k.2})).collect::<Vec<_>>()}))
}

pub fn analyse_cmd(e: &mut Engine, p: &Json) -> Res {
    let (cid, lid, uid) = locate(e, p)?;
    let pr = super::prop::prop_of(e, cid, lid, uid)?;
    let i = index_of(pr, p)?;
    let mut m = pr.modifiers[i].clone();
    if m.kind != ModKind::Audio {
        return Err("only an Audio modifier listens to sound".into());
    }
    analyse(e, cid, lid, &mut m)?;
    let beats = m.beats.len();
    let pr = prop_mut(e, cid, lid, uid)?;
    pr.modifiers[i] = m;
    let list = listing(pr);
    e.set_label("Analyse Audio");
    Ok(json!({"beats": beats, "modifiers": list}))
}

pub fn bake(e: &mut Engine, p: &Json) -> Res {
    let (cid, lid, uid) = locate(e, p)?;
    let comp = e.project.comp(cid).ok_or("no composition")?;
    let l = comp.layer(lid).ok_or("no layer")?;
    let pr = l.props.find(uid).ok_or("that is a group, not a property")?;
    if pr.modifiers.is_empty() {
        return Err(format!("{} has no modifiers to bake", pr.name));
    }
    let fd = comp.frame_duration();
    let (a, b) = match (pf(p, "start"), pf(p, "end")) {
        (Some(a), Some(b)) => (a, b),
        _ => (l.in_point.max(comp.work_area[0]), l.out_point.min(comp.work_area[1])),
    };
    let mut keys: Vec<Key> = vec![];
    let mut t = a;
    while t <= b + 1e-9 && keys.len() < 100_000 {
        let v: Value = Eval::new(&e.project, cid, comp, t).value(l, pr);
        let lt = l.layer_time(t);
        if !keys.last().is_some_and(|k| same_time(k.time, lt)) {
            keys.push(Key::new(lt, v, pr.spatial));
        }
        t += fd;
    }
    let n = keys.len();
    let pr = prop_mut(e, cid, lid, uid)?;
    pr.keys = keys;
    pr.modifiers.clear();
    e.set_label("Bake Modifiers");
    Ok(json!({"keys": n}))
}
