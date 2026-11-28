//! 预设形状手柄求值与拖动(规则源: OnlyOffice AdjustmentTracks.js 的两点标定法)。
//! 标定: 把 adj 分别设为 min/max 重算 guide,记下手柄位置,得线性系数;
//! 拖动时 new = min + coeff*(鼠标 - minPos),并夹到 [min,max]。
//! 坐标均为形状局部坐标(未旋转/翻转,调用方先用形状逆变换转换)。
//! 与 OnlyOffice 差异: Polar 半径标定的圆心一律用 (w/2, h/2)(其源码第一次误用 w/2)。

use std::collections::HashMap;
use crate::preset_geometry::{builtin_constants, eval_guide, PresetShapeFormula};
use crate::preset_handles::{find_preset_handles, HandleKind};

type Ctx = HashMap<&'static str, f64>;

fn build_ctx(f: &PresetShapeFormula, w: f64, h: f64, ov: &HashMap<&str, f64>) -> Ctx {
    let mut ctx = builtin_constants(w, h);
    for &(n, d) in f.default_adj {
        ctx.insert(n, ov.get(n).copied().unwrap_or(d));
    }
    for g in f.guides {
        eval_guide(g, &mut ctx);
    }
    ctx
}

/// 数字字面量或 guide 名(与 OnlyOffice parseInt/isNaN 判断一致)。
fn val(s: &str, ctx: &Ctx) -> f64 {
    match s.parse::<f64>() {
        Ok(v) => v,
        Err(_) => ctx.get(s).copied().unwrap_or(0.0),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HandleInfo {
    pub index: usize,
    pub kind: HandleKind,
    pub x: f64,
    pub y: f64,
}

/// 求当前所有手柄的局部坐标位置。
pub fn eval_handles(f: &PresetShapeFormula, w: f64, h: f64, ov: &HashMap<&str, f64>) -> Vec<HandleInfo> {
    let ctx = build_ctx(f, w, h, ov);
    find_preset_handles(f.name)
        .iter()
        .enumerate()
        .map(|(index, hd)| HandleInfo {
            index,
            kind: hd.kind,
            x: val(hd.pos_x, &ctx),
            y: val(hd.pos_y, &ctx),
        })
        .collect()
}

struct Cal {
    name: &'static str,
    v0: f64,
    p0: f64,
    coeff: f64,
    lo: f64,
    hi: f64,
}

impl Cal {
    fn solve(&self, real: f64) -> (&'static str, f64) {
        let v = self.v0 + self.coeff * (real - self.p0);
        (self.name, v.clamp(self.lo, self.hi))
    }
}

fn calibrate(
    f: &PresetShapeFormula, w: f64, h: f64, ov: &HashMap<&str, f64>, base: &Ctx,
    r: &'static str, min_s: &str, max_s: &str, pos: &dyn Fn(&Ctx) -> f64,
) -> Option<Cal> {
    if !f.default_adj.iter().any(|(n, _)| *n == r) {
        return None;
    }
    let minv = val(min_s, base);
    let maxv = val(max_s, base);
    let at = |v: f64| {
        let mut o = ov.clone();
        o.insert(r, v);
        pos(&build_ctx(f, w, h, &o))
    };
    let (pa, pb) = (at(minv), at(maxv));
    if (pb - pa).abs() <= 1e-9 {
        return None;
    }
    Some(Cal { name: r, v0: minv, p0: pa, coeff: (maxv - minv) / (pb - pa), lo: minv.min(maxv), hi: minv.max(maxv) })
}

/// 拖动第 index 个手柄到局部坐标 (px,py),返回需要写回的 (adj名, 新值)。
/// 无此手柄或该轴不可拖(位置不随 adj 变化)时对应项缺省。
pub fn drag_handle(
    f: &PresetShapeFormula, w: f64, h: f64, ov: &HashMap<&str, f64>,
    index: usize, px: f64, py: f64,
) -> Vec<(&'static str, f64)> {
    let hs = find_preset_handles(f.name);
    let Some(hd) = hs.get(index) else { return vec![] };
    let base = build_ctx(f, w, h, ov);
    let mut out = Vec::new();
    match hd.kind {
        HandleKind::Xy => {
            if let Some(r) = hd.ref_a {
                let pos = |c: &Ctx| val(hd.pos_x, c);
                if let Some(c) = calibrate(f, w, h, ov, &base, r, hd.min_a, hd.max_a, &pos) {
                    out.push(c.solve(px));
                }
            }
            if let Some(r) = hd.ref_b {
                let pos = |c: &Ctx| val(hd.pos_y, c);
                if let Some(c) = calibrate(f, w, h, ov, &base, r, hd.min_b, hd.max_b, &pos) {
                    out.push(c.solve(py));
                }
            }
        }
        HandleKind::Polar => {
            let (cx, cy) = (w * 0.5, h * 0.5);
            let (mut dx, mut dy) = (px - cx, py - cy);
            if let Some(r) = hd.ref_b {
                let pos = |c: &Ctx| (val(hd.pos_x, c) - cx).hypot(val(hd.pos_y, c) - cy);
                if let Some(c) = calibrate(f, w, h, ov, &base, r, hd.min_b, hd.max_b, &pos) {
                    out.push(c.solve(dx.hypot(dy)));
                }
            }
            if let Some(r) = hd.ref_a {
                if f.default_adj.iter().any(|(n, _)| *n == r) {
                    if f.name == "mathNotEqual" {
                        dx = -dx;
                        dy = -dy;
                    }
                    let mut a = dy.atan2(dx);
                    if a < 0.0 {
                        a += std::f64::consts::TAU;
                    }
                    let deg60k = a.to_degrees() * 60000.0;
                    let (lo, hi) = (val(hd.min_a, &base), val(hd.max_a, &base));
                    out.push((r, deg60k.clamp(lo.min(hi), lo.max(hi))));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preset_geometry::{ALL_PRESET_SHAPES, PIE_FORMULA, ROUND_RECT_FORMULA, WEDGE_RECT_CALLOUT_FORMULA};

    fn near(a: f64, b: f64, eps: f64) -> bool { (a - b).abs() <= eps }

    #[test]
    fn preset_handle_round_rect_single_axis() {
        let ov = HashMap::new();
        let hs = eval_handles(&ROUND_RECT_FORMULA, 100.0, 100.0, &ov);
        assert_eq!(hs.len(), 1);
        assert!(near(hs[0].y, 0.0, 1e-6));
        let r = drag_handle(&ROUND_RECT_FORMULA, 100.0, 100.0, &ov, 0, 30.0, 0.0);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].0, "adj");
        assert!(near(r[0].1, 30000.0, 1.0), "got {:?}", r);
        let r = drag_handle(&ROUND_RECT_FORMULA, 100.0, 100.0, &ov, 0, 80.0, 0.0);
        assert!(near(r[0].1, 50000.0, 1e-6), "上限夹取 got {:?}", r);
        let r = drag_handle(&ROUND_RECT_FORMULA, 100.0, 100.0, &ov, 0, -5.0, 0.0);
        assert!(near(r[0].1, 0.0, 1e-6), "下限夹取 got {:?}", r);
    }

    #[test]
    fn preset_handle_wedge_rect_callout_two_axes() {
        let ov = HashMap::new();
        let r = drag_handle(&WEDGE_RECT_CALLOUT_FORMULA, 100.0, 100.0, &ov, 0, 50.0, 150.0);
        assert_eq!(r.len(), 2, "got {:?}", r);
        let a1 = r.iter().find(|x| x.0 == "adj1").unwrap().1;
        let a2 = r.iter().find(|x| x.0 == "adj2").unwrap().1;
        assert!(near(a1, 0.0, 1.0), "adj1 {a1}");
        assert!(near(a2, 100000.0, 1.0), "adj2 {a2}");
    }

    #[test]
    fn preset_handle_pie_polar_angle() {
        let ov = HashMap::new();
        let r = drag_handle(&PIE_FORMULA, 100.0, 100.0, &ov, 1, 50.0, 90.0);
        assert_eq!(r.len(), 1, "got {:?}", r);
        assert_eq!(r[0].0, "adj2");
        assert!(near(r[0].1, 5_400_000.0, 1.0), "got {:?}", r);
        let r = drag_handle(&PIE_FORMULA, 100.0, 100.0, &ov, 0, 50.0, 10.0);
        assert_eq!(r[0].0, "adj1");
        assert!(near(r[0].1, 16_200_000.0, 1.0), "got {:?}", r);
    }

    /// 全量体检: 所有手柄引用的 adj 名、guide 名都必须能在该形状 ctx 里找到。
    /// 用来抓"脚本移植后被手工修正过 guide 名"而与 OnlyOffice 手柄表对不上的形状。
    #[test]
    fn preset_handle_all_refs_resolve() {
        let ov = HashMap::new();
        let mut bad: Vec<String> = Vec::new();
        for f in ALL_PRESET_SHAPES.iter() {
            let ctx = build_ctx(f, 100.0, 100.0, &ov);
            for (i, hd) in find_preset_handles(f.name).iter().enumerate() {
                for r in [hd.ref_a, hd.ref_b].into_iter().flatten() {
                    if !f.default_adj.iter().any(|(n, _)| *n == r) {
                        bad.push(format!("{} #{i}: adj引用 {r} 不在 default_adj", f.name));
                    }
                }
                for s in [hd.min_a, hd.max_a, hd.min_b, hd.max_b, hd.pos_x, hd.pos_y] {
                    if s.parse::<f64>().is_err() && !ctx.contains_key(s) {
                        bad.push(format!("{} #{i}: 名字 {s} 不在 ctx", f.name));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "手柄引用对不上:\n{}", bad.join("\n"));
    }
}

// ===== v380: 页面坐标 <-> 形状局部坐标 =====
// 与 preset_geometry::map_connection_point_to_global 同一约定:
// 局部 -> 减中心 -> flip_h -> flip_v -> 顺时针旋转 -> 加回中心。
// 逆变换顺序相反。shear 不参与(与连接点映射一致)。
use crate::common::Transform;

pub fn local_to_global(t: &Transform, lx: f64, ly: f64) -> (f64, f64) {
    let (w, h) = (t.extent.0 as f64, t.extent.1 as f64);
    let (ox, oy) = (t.offset.0 as f64, t.offset.1 as f64);
    let mut x = lx - w / 2.0;
    let mut y = ly - h / 2.0;
    if t.flip_h.unwrap_or(false) { x = -x; }
    if t.flip_v.unwrap_or(false) { y = -y; }
    let rot = t.rotation.unwrap_or(0.0) as f64;
    if rot != 0.0 {
        let (s, c) = rot.to_radians().sin_cos();
        let (rx, ry) = (x * c - y * s, x * s + y * c);
        x = rx;
        y = ry;
    }
    (ox + w / 2.0 + x, oy + h / 2.0 + y)
}

pub fn global_to_local(t: &Transform, gx: f64, gy: f64) -> (f64, f64) {
    let (w, h) = (t.extent.0 as f64, t.extent.1 as f64);
    let (ox, oy) = (t.offset.0 as f64, t.offset.1 as f64);
    let mut x = gx - ox - w / 2.0;
    let mut y = gy - oy - h / 2.0;
    let rot = t.rotation.unwrap_or(0.0) as f64;
    if rot != 0.0 {
        let (s, c) = (-rot).to_radians().sin_cos();
        let (rx, ry) = (x * c - y * s, x * s + y * c);
        x = rx;
        y = ry;
    }
    if t.flip_v.unwrap_or(false) { y = -y; }
    if t.flip_h.unwrap_or(false) { x = -x; }
    (x + w / 2.0, y + h / 2.0)
}

#[cfg(test)]
mod transform_tests_v380 {
    use super::*;

    fn near(a: f64, b: f64) -> bool { (a - b).abs() < 1e-3 }

    #[test]
    fn transform_rot90_right_mid_goes_bottom_mid() {
        let mut t = Transform::from_rect(0.0, 0.0, 100.0, 100.0);
        t.rotation = Some(90.0);
        let (gx, gy) = local_to_global(&t, 100.0, 50.0);
        assert!(near(gx, 50.0) && near(gy, 100.0), "got {gx},{gy}");
    }

    #[test]
    fn transform_roundtrip_rot_and_flip() {
        let mut t = Transform::from_rect(10.0, 20.0, 100.0, 60.0);
        t.rotation = Some(30.0);
        t.flip_h = Some(true);
        t.flip_v = Some(true);
        for &(lx, ly) in &[(0.0, 0.0), (30.0, 10.0), (100.0, 60.0), (-5.0, 77.0)] {
            let (gx, gy) = local_to_global(&t, lx, ly);
            let (bx, by) = global_to_local(&t, gx, gy);
            assert!(near(bx, lx) && near(by, ly), "({lx},{ly}) -> ({bx},{by})");
        }
        let (cx, cy) = local_to_global(&t, 50.0, 30.0);
        assert!(near(cx, 60.0) && near(cy, 50.0), "中心应不动 got {cx},{cy}");
    }
}
