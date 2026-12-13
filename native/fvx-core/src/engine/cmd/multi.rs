use serde_json::{Value as Json, json};

use crate::engine::{Engine, Res, pb, pf, ps};
use crate::model::Value;

pub const MODES: [&str; 7] = ["uniform", "linear", "relative", "additive", "multiply", "periodic", "random"];

#[derive(Clone, Debug)]
pub struct Settings {
    pub mode: usize,
    pub proportional: bool,
    pub multiplier: f64,
    pub frequency: f64,
    pub signed: bool,
    pub seed: i64,
    pub amplitude: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self { mode: 0, proportional: false, multiplier: 0.5, frequency: 0.5, signed: true, seed: 0, amplitude: 1.0 }
    }
}

impl Settings {
    pub fn name(&self) -> &'static str {
        MODES[self.mode.min(MODES.len() - 1)]
    }

    pub fn to_json(&self) -> Json {
        json!({
            "mode": self.name(), "modes": MODES, "proportional": self.proportional, "multiplier": round(self.multiplier),
            "frequency": round(self.frequency), "signed": self.signed, "seed": self.seed, "amplitude": round(self.amplitude),
        })
    }

    pub fn weight(&self, rank: i64, above: i64, below: i64, salt: u64) -> f64 {
        if rank == 0 {
            return 1.0;
        }
        let k = rank.unsigned_abs() as f64;
        match self.name() {
            "linear" => {
                let span = if self.proportional { if rank < 0 { above } else { below } } else { above.max(below) };
                if span <= 0 { 1.0 } else { (1.0 - k / span as f64).max(0.0) }
            }
            "additive" => 1.0 + k,
            "multiply" => self.multiplier.powf(k),
            "periodic" => {
                let c = (std::f64::consts::TAU * self.frequency * rank as f64).cos();
                if self.signed { c } else { (c + 1.0) / 2.0 }
            }
            "random" => {
                let r = unit(self.seed, salt);
                (if self.signed { 2.0 * r - 1.0 } else { r }) * self.amplitude
            }
            _ => 1.0,
        }
    }

    pub fn nudge(&mut self, by: i64) {
        match self.name() {
            "multiply" => self.multiplier = round(self.multiplier + 0.01 * by as f64),
            "periodic" => self.frequency = round((self.frequency + 0.01 * by as f64).max(0.0)),
            "random" => self.seed += by,
            _ => {}
        }
    }
}

fn round(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

fn unit(seed: i64, salt: u64) -> f64 {
    let mut z = (seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

#[derive(Clone, Debug)]
pub struct Drag {
    merge: String,
    layers: Vec<(u64, f64, f64, f64)>,
    props: Vec<(u64, u64, f64, Json)>,
}

fn fresh(e: &Engine, merge: &str) -> bool {
    merge.is_empty() || e.multi_drag.as_ref().is_none_or(|d| d.merge != merge)
}

pub fn ranks(e: &Engine, cid: u64, ids: &[u64], active: u64) -> Result<Vec<(u64, i64, i64, i64)>, String> {
    let comp = e.project.comp(cid).ok_or("no comp")?;
    let mut order: Vec<(usize, u64)> = ids.iter().filter_map(|id| comp.layers.iter().position(|l| l.id == *id).map(|i| (i, *id))).collect();
    order.sort();
    order.dedup();
    let at = order.iter().position(|(_, id)| *id == active).ok_or("the active layer must be one of `layers`")? as i64;
    let n = order.len() as i64;
    Ok(order.iter().enumerate().map(|(i, (_, id))| (*id, i as i64 - at, at, n - 1 - at)).collect())
}

pub fn settings(e: &mut Engine, p: &Json) -> Res {
    let s = &mut e.multi_edit;
    if let Some(m) = ps(p, "mode") {
        s.mode = MODES.iter().position(|x| x.eq_ignore_ascii_case(m)).ok_or_else(|| format!("mode is one of {}", MODES.join(", ")))?;
    }
    if let Some(c) = p.get("cycle").and_then(Json::as_i64) {
        s.mode = (s.mode as i64 + c).rem_euclid(MODES.len() as i64) as usize;
    }
    if let Some(n) = p.get("nudge").and_then(Json::as_i64) {
        s.nudge(n);
    }
    if let Some(v) = pb(p, "proportional") {
        s.proportional = v;
    }
    if let Some(v) = pf(p, "multiplier") {
        s.multiplier = round(v);
    }
    if let Some(v) = pf(p, "frequency") {
        s.frequency = round(v.max(0.0));
    }
    if let Some(v) = pb(p, "signed") {
        s.signed = v;
    }
    if let Some(v) = p.get("seed").and_then(Json::as_i64) {
        s.seed = v;
    }
    if let Some(v) = pf(p, "amplitude") {
        s.amplitude = round(v);
    }
    Ok(s.to_json())
}

pub fn offset(e: &mut Engine, p: &Json) -> Res {
    let (cid, ids) = e.layers_param(p)?;
    let active = p.get("active").and_then(Json::as_u64).or_else(|| ids.first().copied()).ok_or("pass `layers`")?;
    let delta = pf(p, "delta").ok_or("pass `delta`, the active layer's offset in seconds since the drag began")?;
    let merge = ps(p, "merge").unwrap_or("").to_string();
    let fd = e.project.comp(cid).map(|c| c.frame_duration()).unwrap_or(1.0 / 30.0);
    if fresh(e, &merge) {
        let mut layers = vec![];
        for id in &ids {
            let l = e.layer_ref(cid, *id)?;
            layers.push((*id, l.start_time, l.in_point, l.out_point));
        }
        e.multi_drag = Some(Drag { merge: merge.clone(), layers, props: vec![] });
    }
    let drag = e.multi_drag.clone().ok_or("no drag")?;
    let s = e.multi_edit.clone();
    let mut out = vec![];
    for (id, rank, above, below) in ranks(e, cid, &ids, active)? {
        let Some(&(_, st, ip, op)) = drag.layers.iter().find(|x| x.0 == id) else { continue };
        let d = if rank == 0 { delta } else { (delta * s.weight(rank, above, below, id) / fd).round() * fd };
        let l = e.layer_mut(cid, id)?;
        l.start_time = st + d;
        l.in_point = ip + d;
        l.out_point = op + d;
        out.push(json!({"layer": id, "offset": round(d)}));
    }
    e.set_label(format!("Offset {} Layers ({})", out.len(), s.name()));
    Ok(json!({"mode": s.name(), "layers": out}))
}

pub fn reset_offset(e: &mut Engine, p: &Json) -> Res {
    let (cid, ids) = e.layers_param(p)?;
    let active = p.get("active").and_then(Json::as_u64).or_else(|| ids.first().copied()).ok_or("select the layers to line up")?;
    let start = e.layer_ref(cid, active)?.start_time;
    let mut moved = 0;
    for id in &ids {
        let l = e.layer_mut(cid, *id)?;
        let d = start - l.start_time;
        if d.abs() > 1e-9 {
            l.start_time += d;
            l.in_point += d;
            l.out_point += d;
            moved += 1;
        }
    }
    e.set_label("Reset Time Offset");
    Ok(json!({"moved": moved, "start": start}))
}

fn targets(e: &Engine, cid: u64, lid: u64, uid: u64, p: &Json) -> Result<Vec<(u64, u64)>, String> {
    if let Some(list) = p.get("targets").and_then(Json::as_array) {
        return Ok(list.iter().filter_map(|t| Some((t.get(0)?.as_u64()?, t.get(1)?.as_u64()?))).collect());
    }
    let path = e.layer_ref(cid, lid)?.props.path_of(uid).ok_or("no property")?;
    let sel = &e.state.selected_props;
    let mut out = vec![];
    if sel.contains(&(lid, uid)) && sel.len() > 1 {
        for &(l, u) in sel {
            if e.layer_ref(cid, l).ok().and_then(|x| x.props.path_of(u)).is_some_and(|q| same_kind(&q, &path)) {
                out.push((l, u));
            }
        }
    } else if e.state.selected_layers.contains(&lid) {
        for &l in &e.state.selected_layers {
            if let Ok(layer) = e.layer_ref(cid, l)
                && let Some(u) = layer.props.resolve_uid(&path)
                && layer.props.find(u).is_some()
            {
                out.push((l, u));
            }
        }
    }
    if !out.contains(&(lid, uid)) {
        out.push((lid, uid));
    }
    Ok(out)
}

fn same_kind(a: &str, b: &str) -> bool {
    a.rsplit('/').next() == b.rsplit('/').next()
}

pub fn set(e: &mut Engine, p: &Json) -> Res {
    let (cid, lid, uid) = super::prop::locate(e, p)?;
    let jv = p.get("value").ok_or("pass `value`")?.clone();
    let merge = ps(p, "merge").unwrap_or("").to_string();
    let now = e.time_of(cid);
    let list = targets(e, cid, lid, uid, p)?;
    if fresh(e, &merge) {
        let mut props = vec![];
        for &(l, u) in &list {
            let layer = e.layer_ref(cid, l)?;
            let lt = layer.layer_time(now);
            let pr = layer.props.find(u).ok_or("that is a group, not a property")?;
            props.push((l, u, lt, pr.at(lt).to_json()));
        }
        e.multi_drag = Some(Drag { merge: merge.clone(), layers: vec![], props });
    }
    let drag = e.multi_drag.clone().ok_or("no drag")?;
    let s = e.multi_edit.clone();
    let start_of = |l: u64, u: u64| drag.props.iter().find(|x| x.0 == l && x.1 == u).cloned();
    let (_, _, alt, a0) = start_of(lid, uid).ok_or("the edited property must be one of the targets")?;
    let base = e.layer_ref(cid, lid)?.props.find(uid).ok_or("no property")?.at(alt);
    let a0v = base.parse_like(&a0, &[]).unwrap_or_else(|_| base.clone());
    let a1v = a0v.parse_like(&jv, &options_of(e, cid, lid, uid)).map_err(|err| err.to_string())?;
    let (c0, c1) = (a0v.components(), a1v.components());
    let numeric = !c0.is_empty() && c0.len() == c1.len() && !matches!(a0v, Value::Path(_));
    let layer_ids: Vec<u64> = list.iter().map(|x| x.0).collect();
    let rank_of = ranks(e, cid, &layer_ids, lid)?;
    let per: std::collections::HashMap<u64, Vec<f64>> = p
        .get("deltas")
        .and_then(Json::as_object)
        .map(|m| m.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_array()?.iter().filter_map(Json::as_f64).collect()))).collect())
        .unwrap_or_default();
    let mut changed = 0;
    for &(l, u) in &list {
        let Some((_, _, lt, j0)) = start_of(l, u) else { continue };
        let (rank, above, below) = rank_of.iter().find(|x| x.0 == l).map(|x| (x.1, x.2, x.3)).unwrap_or((0, 0, 0));
        let layer = e.layer_ref(cid, l)?;
        let pr = layer.props.find(u).ok_or("no property")?;
        if pr.static_only && pr.is_animated() {
            continue;
        }
        let cur = pr.at(lt);
        let v0 = cur.parse_like(&j0, &[]).unwrap_or_else(|_| cur.clone());
        let nv = if l == lid && u == uid {
            a1v.clone()
        } else if numeric && v0.components().len() == c0.len() && !matches!(v0, Value::Path(_)) {
            let mut c = v0.components();
            let w = s.weight(rank, above, below, l ^ u.rotate_left(17));
            if let Some(own) = per.get(&l) {
                for (i, d) in own.iter().enumerate().take(c.len()) {
                    c[i] += d * w;
                }
                v0.with_components(&c)
            } else {
                for i in 0..c.len() {
                    let d = c1[i] - c0[i];
                    if d == 0.0 {
                        continue;
                    }
                    c[i] = if s.name() == "uniform" { c1[i] } else { c[i] + d * w };
                }
                v0.with_components(&c)
            }
        } else {
            match v0.parse_like(&jv, pr.ui.options()) {
                Ok(v) => v,
                Err(_) => continue,
            }
        };
        let layer = e.layer_mut(cid, l)?;
        let pr = layer.props.find_mut(u).ok_or("no property")?;
        super::prop::set_value_at(pr, nv, Some(lt));
        changed += 1;
    }
    let name = e.layer_ref(cid, lid)?.props.find(uid).map(|x| x.name.clone()).unwrap_or_default();
    e.set_label(if changed > 1 { format!("Change {name} on {changed} Layers ({})", s.name()) } else { format!("Change {name}") });
    Ok(json!({"mode": s.name(), "changed": changed, "value": a1v.to_json()}))
}

fn options_of(e: &Engine, cid: u64, lid: u64, uid: u64) -> Vec<String> {
    e.layer_ref(cid, lid).ok().and_then(|l| l.props.find(uid)).map(|pr| pr.ui.options().to_vec()).unwrap_or_default()
}
