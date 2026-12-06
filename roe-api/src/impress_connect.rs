//! Impress 连接线吸附:连接点查询与连接关系写入(C-ABI)。
//!
//! 几何全部复用 roe-model 的预设表(cxnLst)和 map_connection_point_to_global
//! (已处理 flip/旋转)。Rect/RoundRect/Ellipse/Triangle 不是 PresetPath,
//! 按名字回退到预设表;无法识别的几何回退成矩形四点。
//! 第一期只处理 slide 顶层形状(不含组、表格、连接线自身)。

use std::collections::HashMap;
use std::os::raw::c_char;

use roe_model::common::ShapeGeometry;
use roe_model::impress::{Shape, ShapeContent, Slide};
use roe_model::preset_geometry::{find_preset_shape, get_connection_points, map_connection_point_to_global};
use roe_parser::RoeDocument;

use crate::error::set_last_error;
use crate::handle;

/// 连接线类形状(直线/折线/曲线连接器):自身不作为吸附目标。
pub(crate) fn is_connector_like(shape: &Shape) -> bool {
    match &shape.geometry {
        ShapeGeometry::Line => true,
        ShapeGeometry::PresetPath(d) => {
            let n = d.preset_name.as_str();
            n == "line"
                || n.starts_with("straightConnector")
                || n.starts_with("bentConnector")
                || n.starts_with("curvedConnector")
        }
        _ => false,
    }
}

fn can_connect_to(shape: &Shape) -> bool {
    !is_connector_like(shape) && !matches!(shape.content, ShapeContent::Group { .. } | ShapeContent::Table(_))
}

fn preset_and_adj(shape: &Shape) -> (String, Vec<(String, f64)>) {
    match &shape.geometry {
        ShapeGeometry::PresetPath(d) if !d.preset_name.is_empty() => (d.preset_name.clone(), d.adj_overrides.clone()),
        ShapeGeometry::RoundRect { .. } => ("roundRect".to_string(), vec![]),
        ShapeGeometry::Ellipse => ("ellipse".to_string(), vec![]),
        ShapeGeometry::Triangle => ("triangle".to_string(), vec![]),
        _ => ("rect".to_string(), vec![]),
    }
}

/// 形状全部连接点:(idx, 全局x, 全局y),单位 pt。
pub(crate) fn shape_sites(shape: &Shape) -> Vec<(u32, f32, f32)> {
    let (name, adj) = preset_and_adj(shape);
    let formula = match find_preset_shape(&name).or_else(|| find_preset_shape("rect")) {
        Some(f) => f,
        None => return vec![],
    };
    let adj_map: HashMap<&str, f64> = adj.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let (w, h) = shape.position.extent;
    get_connection_points(formula, w as f64, h as f64, &adj_map)
        .into_iter()
        .map(|cp| {
            let (gx, gy) = map_connection_point_to_global(&cp, &shape.position);
            (cp.idx as u32, gx, gy)
        })
        .collect()
}

/// 点是否落在形状(考虑旋转)外接框外扩 margin 的范围内。
fn near_bbox(shape: &Shape, x: f32, y: f32, margin: f32) -> bool {
    let t = &shape.position;
    let (w, h) = t.extent;
    let mut dx = x - (t.offset.0 + w / 2.0);
    let mut dy = y - (t.offset.1 + h / 2.0);
    if let Some(r) = t.rotation {
        if r != 0.0 {
            let (s, c) = (-r).to_radians().sin_cos();
            let rx = dx * c - dy * s;
            let ry = dx * s + dy * c;
            dx = rx;
            dy = ry;
        }
    }
    dx.abs() <= w / 2.0 + margin && dy.abs() <= h / 2.0 + margin
}

pub(crate) struct SnapResult {
    /// 光标附近应显示连接点的形状:(shape_id, 全部连接点)
    pub near: Option<(u32, Vec<(u32, f32, f32)>)>,
    /// 半径内最近的吸附点:(shape_id, idx, x, y)
    pub snap: Option<(u32, u32, f32, f32)>,
}

pub(crate) fn snap_core(slide: &Slide, x: f32, y: f32, radius: f32, exclude: Option<u32>) -> SnapResult {
    let ok = |s: &Shape| Some(s.id) != exclude && can_connect_to(s);
    let near = slide
        .shapes
        .iter()
        .rev()
        .find(|s| ok(s) && near_bbox(s, x, y, (radius * 3.0).max(6.0)))
        .map(|s| (s.id, shape_sites(s)));
    let mut best: Option<(f32, u32, u32, f32, f32)> = None;
    for s in slide.shapes.iter().filter(|s| ok(s)) {
        if !near_bbox(s, x, y, radius) {
            continue;
        }
        for (idx, px, py) in shape_sites(s) {
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d <= radius && best.map_or(true, |b| d < b.0) {
                best = Some((d, s.id, idx, px, py));
            }
        }
    }
    SnapResult { near, snap: best.map(|b| (b.1, b.2, b.3, b.4)) }
}

fn to_json(r: &SnapResult) -> String {
    let near = match &r.near {
        Some((id, pts)) => {
            let items: Vec<String> = pts
                .iter()
                .map(|(i, x, y)| format!("{{\"idx\":{},\"x\":{:.2},\"y\":{:.2}}}", i, x, y))
                .collect();
            format!("{{\"shape_id\":{},\"points\":[{}]}}", id, items.join(","))
        }
        None => "null".to_string(),
    };
    let snap = match &r.snap {
        Some((id, idx, x, y)) => {
            format!("{{\"shape_id\":{},\"idx\":{},\"x\":{:.2},\"y\":{:.2}}}", id, idx, x, y)
        }
        None => "null".to_string(),
    };
    format!("{{\"near\":{},\"snap\":{}}}", near, snap)
}

/// 吸附查询。坐标/半径单位 pt(slide 坐标)。exclude_id<0 表示不排除。
/// 返回 JSON:{"near":{"shape_id","points":[{idx,x,y}...]}|null,"snap":{"shape_id","idx","x","y"}|null}
/// 失败返回 null 指针(见 roe_last_error_message)。调用方需 roe_free_string。
#[no_mangle]
pub extern "C" fn roe_impress_snap_query(
    handle: u64,
    slide_idx: u32,
    x: f32,
    y: f32,
    radius: f32,
    exclude_id: i32,
) -> *mut c_char {
    let r = handle::with_entry(handle, |entry| {
        let RoeDocument::Impress(pres) = &entry.doc else {
            return Err("非 Impress 文档".to_string());
        };
        let slide = pres
            .slides
            .get(slide_idx as usize)
            .ok_or_else(|| format!("slide_idx={slide_idx} 越界"))?;
        let ex = if exclude_id < 0 { None } else { Some(exclude_id as u32) };
        Ok(to_json(&snap_core(slide, x, y, radius, ex)))
    });
    match r {
        Some(Ok(j)) => match std::ffi::CString::new(j) {
            Ok(cs) => cs.into_raw(),
            Err(e) => {
                set_last_error(format!("roe_impress_snap_query: {e}"));
                std::ptr::null_mut()
            }
        },
        Some(Err(m)) => {
            set_last_error(format!("roe_impress_snap_query: {m}"));
            std::ptr::null_mut()
        }
        None => {
            set_last_error("roe_impress_snap_query: 无效句柄".to_string());
            std::ptr::null_mut()
        }
    }
}

/// 写入/解除连接线端点的连接关系。end: 0=起点(stCxn) 1=终点(endCxn)。
/// target_id<0 表示解除。只接受直线类连接线,目标必须是可连接的顶层形状且不是线自身。
#[no_mangle]
pub extern "C" fn roe_impress_set_connection(
    handle: u64,
    slide_idx: u32,
    line_id: u32,
    end: u32,
    target_id: i32,
    idx: u32,
) -> bool {
    let r = handle::with_entry(handle, |entry| {
        let RoeDocument::Impress(pres) = &mut entry.doc else {
            return Err("非 Impress 文档".to_string());
        };
        let slide = pres
            .slides
            .get_mut(slide_idx as usize)
            .ok_or_else(|| format!("slide_idx={slide_idx} 越界"))?;
        let value = if target_id < 0 {
            None
        } else {
            let t = target_id as u32;
            if t == line_id {
                return Err("目标不能是线自身".to_string());
            }
            if !slide.shapes.iter().any(|s| s.id == t && can_connect_to(s)) {
                return Err(format!("目标形状 {t} 不存在或不可连接"));
            }
            Some((t, idx))
        };
        let line = slide
            .shapes
            .iter_mut()
            .find(|s| s.id == line_id)
            .ok_or_else(|| format!("shape_id={line_id} 不存在"))?;
        if !crate::impress_geometry::shape_is_line(line) {
            return Err("形状不是直线".to_string());
        }
        if end == 0 {
            line.st_cxn = value;
        } else {
            line.end_cxn = value;
        }
        Ok(())
    });
    match r {
        Some(Ok(())) => true,
        Some(Err(m)) => {
            set_last_error(format!("roe_impress_set_connection: {m}"));
            false
        }
        None => {
            set_last_error("roe_impress_set_connection: 无效句柄".to_string());
            false
        }
    }
}

/// 直线两端点(slide 全局坐标 pt):本地 (0,0)/(w,h) 先 flip 再绕中心顺时针旋转,与 map_connection_point_to_global 同序。
fn line_endpoints(t: &roe_model::common::Transform) -> ((f32, f32), (f32, f32)) {
    let (w, h) = t.extent;
    let map = |lx: f32, ly: f32| -> (f32, f32) {
        let mut x = lx - w / 2.0;
        let mut y = ly - h / 2.0;
        if t.flip_h.unwrap_or(false) { x = -x; }
        if t.flip_v.unwrap_or(false) { y = -y; }
        if let Some(r) = t.rotation {
            if r != 0.0 {
                let (s, c) = r.to_radians().sin_cos();
                let (rx, ry) = (x * c - y * s, x * s + y * c);
                x = rx;
                y = ry;
            }
        }
        (t.offset.0 + w / 2.0 + x, t.offset.1 + h / 2.0 + y)
    };
    (map(0.0, 0.0), map(w, h))
}

/// 目标形状变换后,重算当前页所有连在它上面的直线端点(只改被连接的那一端)。返回更新的线条数。
/// 目标形状上找不到对应 idx 的连接点时跳过该端;不修改 st_cxn/end_cxn。
pub(crate) fn reroute_core(slide: &mut Slide, shape_id: u32) -> u32 {
    let sites: Vec<(u32, f32, f32)> = match slide.shapes.iter().find(|s| s.id == shape_id) {
        Some(s) => shape_sites(s),
        None => return 0,
    };
    let site_of = |c: Option<(u32, u32)>| -> Option<(f32, f32)> {
        let (t, i) = c?;
        if t != shape_id { return None; }
        sites.iter().find(|s| s.0 == i).map(|s| (s.1, s.2))
    };
    let mut n = 0;
    for line in slide.shapes.iter_mut() {
        if line.id == shape_id || !crate::impress_geometry::shape_is_line(line) {
            continue;
        }
        let new_st = site_of(line.st_cxn);
        let new_end = site_of(line.end_cxn);
        if new_st.is_none() && new_end.is_none() {
            continue;
        }
        let (p0, p1) = line_endpoints(&line.position);
        let a = new_st.unwrap_or(p0);
        let b = new_end.unwrap_or(p1);
        let (ow, oh) = (line.position.w(), line.position.h());
        line.position.offset = (a.0.min(b.0), a.1.min(b.1));
        line.position.extent = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
        line.position.rotation = Some(0.0);
        line.position.flip_h = Some(a.0 > b.0);
        line.position.flip_v = Some(a.1 > b.1);
        crate::impress_geometry::reflow_geometry(line, ow, oh);
        n += 1;
    }
    n
}

/// 形状移动/缩放/旋转后调用:重算连在该形状上的直线连接线端点。返回更新的线条数,失败返回 -1。
#[no_mangle]
pub extern "C" fn roe_impress_reroute_connectors(handle: u64, slide_idx: u32, shape_id: u32) -> i32 {
    let r = handle::with_entry(handle, |entry| {
        let RoeDocument::Impress(pres) = &mut entry.doc else {
            return Err("非 Impress 文档".to_string());
        };
        let slide = pres
            .slides
            .get_mut(slide_idx as usize)
            .ok_or_else(|| format!("slide_idx={slide_idx} 越界"))?;
        Ok(reroute_core(slide, shape_id))
    });
    match r {
        Some(Ok(n)) => n as i32,
        Some(Err(m)) => {
            set_last_error(format!("roe_impress_reroute_connectors: {m}"));
            -1
        }
        None => {
            set_last_error("roe_impress_reroute_connectors: 无效句柄".to_string());
            -1
        }
    }
}

#[cfg(test)]
mod tests_connect {
    use super::*;
    use roe_model::common::{ShapeStyle, Transform};
    use roe_model::impress::{AnimationNode, TextAnchor, TextAutofit, TextBodyProps, TextVert};

    fn mk(id: u32, x: f32, y: f32, w: f32, h: f32, g: ShapeGeometry, rot: Option<f32>, fh: Option<bool>) -> Shape {
        let mut position = Transform::from_rect(x, y, w, h);
        position.rotation = rot;
        position.flip_h = fh;
        Shape {
            id,
            geometry: g,
            position,
            style: ShapeStyle::default(),
            content: ShapeContent::Text(vec![]),
            text_body: TextBodyProps {
                autofit: TextAutofit::NoAutofit,
                wrap: true,
                anchor: TextAnchor::Top,
                ins_l: None, ins_r: None, ins_t: None, ins_b: None,
                vert: TextVert::default(),
                lst_style_xml: None,
            },
            placeholder: None,
            st_cxn: None,
            end_cxn: None,
        }
    }

    fn slide(shapes: Vec<Shape>) -> Slide {
        Slide { hidden: false,
            layout_idx: None,
            shapes,
            master_idx: None,
            animation_tree: AnimationNode::default(),
            transition: None,
            notes: None,
            background: None,
            layout_shapes: vec![],
        }
    }

    fn near(a: f32, b: f32) -> bool { (a - b).abs() < 0.01 }

    #[test]
    fn reroute_follows_moved_target_only_connected_end() {
        let r1 = mk(1, 0.0, 0.0, 100.0, 60.0, ShapeGeometry::Rect, None, None);
        let r2 = mk(2, 200.0, 100.0, 100.0, 60.0, ShapeGeometry::Rect, None, None);
        let mut ln = mk(3, 100.0, 30.0, 100.0, 100.0, ShapeGeometry::Line, None, None);
        ln.st_cxn = Some((1, 3));
        ln.end_cxn = Some((2, 1));
        let mut sl = slide(vec![r1, r2, ln]);
        sl.shapes[1].position.offset = (300.0, 100.0);
        assert_eq!(reroute_core(&mut sl, 2), 1);
        let l = &sl.shapes[2];
        assert!(near(l.position.offset.0, 100.0) && near(l.position.offset.1, 30.0), "{:?}", l.position.offset);
        assert!(near(l.position.extent.0, 200.0) && near(l.position.extent.1, 100.0), "{:?}", l.position.extent);
        assert_eq!(l.position.flip_h, Some(false));
        assert_eq!(l.st_cxn, Some((1, 3)));
        assert_eq!(l.end_cxn, Some((2, 1)));
        // 移动到起点左侧 -> flip_h
        sl.shapes[1].position.offset = (-100.0, 100.0);
        assert_eq!(reroute_core(&mut sl, 2), 1);
        assert_eq!(sl.shapes[2].position.flip_h, Some(true));
    }

    #[test]
    fn reroute_rotated_line_keeps_other_end() {
        // 线:offset(0,20) extent(100,40) 旋转90:起点(70,-10) 终点(30,90);终点连矩形1 idx3=(100,30)
        let r1 = mk(1, 0.0, 0.0, 100.0, 60.0, ShapeGeometry::Rect, None, None);
        let mut ln = mk(3, 0.0, 20.0, 100.0, 40.0, ShapeGeometry::Line, Some(90.0), None);
        ln.end_cxn = Some((1, 3));
        let (p0, p1) = line_endpoints(&ln.position);
        assert!(near(p0.0, 70.0) && near(p0.1, -10.0), "{:?}", p0);
        assert!(near(p1.0, 30.0) && near(p1.1, 90.0), "{:?}", p1);
        let mut sl = slide(vec![r1, ln]);
        assert_eq!(reroute_core(&mut sl, 1), 1);
        let l = &sl.shapes[1];
        assert!(near(l.position.offset.0, 70.0) && near(l.position.offset.1, -10.0), "{:?}", l.position.offset);
        assert!(near(l.position.extent.0, 30.0) && near(l.position.extent.1, 40.0), "{:?}", l.position.extent);
        assert_eq!(l.position.rotation, Some(0.0));
    }

    #[test]
    fn reroute_unrelated_shape_updates_nothing() {
        let r1 = mk(1, 0.0, 0.0, 100.0, 60.0, ShapeGeometry::Rect, None, None);
        let r2 = mk(2, 200.0, 0.0, 100.0, 60.0, ShapeGeometry::Rect, None, None);
        let mut ln = mk(3, 100.0, 30.0, 100.0, 0.0, ShapeGeometry::Line, None, None);
        ln.st_cxn = Some((1, 3));
        let mut sl = slide(vec![r1, r2, ln]);
        assert_eq!(reroute_core(&mut sl, 2), 0);
    }

    #[test]
    fn rect_four_sites_no_transform() {
        let s = mk(1, 10.0, 20.0, 100.0, 60.0, ShapeGeometry::Rect, None, None);
        let p = shape_sites(&s);
        assert_eq!(p.len(), 4);
        assert!(near(p[0].1, 60.0) && near(p[0].2, 20.0));
        assert!(near(p[1].1, 10.0) && near(p[1].2, 50.0));
        assert!(near(p[2].1, 60.0) && near(p[2].2, 80.0));
        assert!(near(p[3].1, 110.0) && near(p[3].2, 50.0));
    }

    #[test]
    fn rect_rotated_90_top_goes_right() {
        // 中心(50,30);idx0 本地(50,0)相对中心(0,-30),顺时针90度 -> (30,0) -> (80,30)
        let s = mk(1, 0.0, 0.0, 100.0, 60.0, ShapeGeometry::Rect, Some(90.0), None);
        let p = shape_sites(&s);
        assert!(near(p[0].1, 80.0) && near(p[0].2, 30.0), "{:?}", p[0]);
    }

    #[test]
    fn rect_flip_h_swaps_left_right() {
        let s = mk(1, 0.0, 0.0, 100.0, 60.0, ShapeGeometry::Rect, None, Some(true));
        let p = shape_sites(&s);
        assert!(near(p[1].1, 100.0) && near(p[1].2, 30.0), "{:?}", p[1]);
    }

    #[test]
    fn ellipse_geometry_falls_back_to_preset_eight_points() {
        let s = mk(1, 0.0, 0.0, 100.0, 100.0, ShapeGeometry::Ellipse, None, None);
        assert_eq!(shape_sites(&s).len(), 8);
    }

    #[test]
    fn snap_picks_nearest_and_respects_exclude() {
        let sl = slide(vec![mk(1, 0.0, 0.0, 100.0, 60.0, ShapeGeometry::Rect, None, None)]);
        let r = snap_core(&sl, 52.0, 2.0, 6.0, None);
        let s = r.snap.expect("snap");
        assert_eq!((s.0, s.1), (1, 0));
        assert!(near(s.2, 50.0) && near(s.3, 0.0));
        assert!(r.near.is_some());
        assert!(snap_core(&sl, 52.0, 2.0, 6.0, Some(1)).snap.is_none());
        let far = snap_core(&sl, 500.0, 500.0, 6.0, None);
        assert!(far.snap.is_none() && far.near.is_none());
        // 靠近形状但不在任何点的半径内:显示点但不吸附
        let mid = snap_core(&sl, 25.0, -5.0, 6.0, None);
        assert!(mid.snap.is_none() && mid.near.is_some());
    }

    #[test]
    fn line_is_not_a_target() {
        let sl = slide(vec![mk(2, 0.0, 0.0, 100.0, 0.0, ShapeGeometry::Line, None, None)]);
        let r = snap_core(&sl, 50.0, 0.0, 6.0, None);
        assert!(r.snap.is_none() && r.near.is_none());
    }
}
