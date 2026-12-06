//! v383: Impress 公式形状编辑接口。
//! 公式形状 = ShapeContent::Text 且恰有一个公式 Run、其余 Run 全空白(与 v382 渲染判定一致)。
//! 撤销由前台 begin_edit/commit_edit 事务负责,这里不处理。

use std::ffi::CString;
use std::os::raw::c_char;

use roe_model::impress::{Shape, ShapeContent};
use roe_model::writer::{Formula, Paragraph, Run};
use roe_parser::RoeDocument;

use crate::error::set_last_error;
use crate::handle;

const DEFAULT_PT: f32 = 18.0;
const MARK: char = '\u{FFFC}';

fn read_utf8(ptr: *const u8, len: u32) -> Result<String, String> {
    if ptr.is_null() {
        return Err("latex 指针为空".to_string());
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
    std::str::from_utf8(bytes).map(|s| s.to_string()).map_err(|e| format!("非 UTF-8: {e}"))
}

fn build_formula(latex: &str, font_pt: f32) -> Result<Formula, String> {
    if latex.trim().is_empty() {
        return Err("公式为空".to_string());
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<Formula, String> {
        let (w, h, d) = roe_formula::latex_layout_size(latex, font_pt as f64)?;
        let dl = roe_formula::latex_to_display_list(latex, font_pt as f64)?;
        Ok(Formula {
            latex: latex.to_string(),
            width_pt: w as f32,
            height_pt: h as f32,
            depth_pt: d as f32,
            display_list: dl,
            needs_vertical_strike: false,
            base_pt: font_pt,
        })
    }));
    match r {
        Ok(v) => v,
        Err(_) => Err("公式排版内部错误".to_string()),
    }
}

/// 找出公式形状里唯一的公式 run 的位置 (para, run)。不是公式形状返回 None。
fn find_single_formula(paras: &[Paragraph]) -> Option<(usize, usize)> {
    let mut found = None;
    for (pi, p) in paras.iter().enumerate() {
        for (ri, r) in p.runs.iter().enumerate() {
            if r.formula.is_some() {
                if found.is_some() {
                    return None;
                }
                found = Some((pi, ri));
            } else if !r.text.trim().is_empty() {
                return None;
            }
        }
    }
    found
}

fn with_shape<R>(
    handle: u64,
    slide_idx: u32,
    shape_id: u32,
    f: impl FnOnce(&mut Shape) -> Result<R, String>,
) -> Result<R, String> {
    let r = handle::with_entry(handle, |entry| {
        let RoeDocument::Impress(pres) = &mut entry.doc else {
            return Err("非 Impress 文档".to_string());
        };
        let slide = pres
            .slides
            .get_mut(slide_idx as usize)
            .ok_or_else(|| format!("slide_idx={slide_idx} 越界"))?;
        let shape = slide
            .shapes
            .iter_mut()
            .find(|s| s.id == shape_id)
            .ok_or_else(|| format!("shape_id={shape_id} 不存在"))?;
        f(shape)
    });
    match r {
        None => Err("无效句柄".to_string()),
        Some(v) => v,
    }
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn to_ptr(name: &str, res: Result<String, String>) -> *mut c_char {
    match res {
        Ok(s) => match CString::new(s) {
            Ok(cs) => cs.into_raw(),
            Err(e) => {
                set_last_error(format!("{name}: {e}"));
                std::ptr::null_mut()
            }
        },
        Err(m) => {
            set_last_error(format!("{name}: {m}"));
            std::ptr::null_mut()
        }
    }
}

fn run_pt(run: &Run) -> f32 {
    if let Some(sz) = run.font_size {
        return sz;
    }
    match &run.formula {
        Some(f) if f.base_pt > 0.0 => f.base_pt,
        _ => DEFAULT_PT,
    }
}

/// 取公式形状的 LaTeX。成功 `{"latex":"...","font_pt":18}`;不是公式形状返回 null(last_error 说明)。
#[no_mangle]
pub extern "C" fn roe_impress_formula_get(handle: u64, slide_idx: u32, shape_id: u32) -> *mut c_char {
    let res = with_shape(handle, slide_idx, shape_id, |sh| {
        let ShapeContent::Text(paras) = &sh.content else {
            return Err("不是文字形状".to_string());
        };
        let (pi, ri) = find_single_formula(paras).ok_or_else(|| "不是公式形状".to_string())?;
        let run = &paras[pi].runs[ri];
        let f = run.formula.as_ref().unwrap();
        Ok(format!("{{\"latex\":{},\"font_pt\":{}}}", json_str(&f.latex), run_pt(run)))
    });
    to_ptr("roe_impress_formula_get", res)
}

/// 改公式形状的 LaTeX,按该 run 当前字号重排并更新 base_pt。成功 `{"latex":"...","font_pt":N}`。
#[no_mangle]
pub extern "C" fn roe_impress_formula_set(
    handle: u64,
    slide_idx: u32,
    shape_id: u32,
    latex_utf8: *const u8,
    latex_len: u32,
) -> *mut c_char {
    let latex = match read_utf8(latex_utf8, latex_len) {
        Ok(s) => s,
        Err(m) => {
            set_last_error(format!("roe_impress_formula_set: {m}"));
            return std::ptr::null_mut();
        }
    };
    let res = with_shape(handle, slide_idx, shape_id, |sh| {
        let ShapeContent::Text(paras) = &mut sh.content else {
            return Err("不是文字形状".to_string());
        };
        let (pi, ri) = find_single_formula(paras).ok_or_else(|| "不是公式形状".to_string())?;
        let pt = run_pt(&paras[pi].runs[ri]);
        let f = build_formula(&latex, pt)?;
        let algn = paras[pi].alignment;
        let (fw, fh) = (f.width_pt, f.height_pt + f.depth_pt);
        paras[pi].runs[ri].formula = Some(f);
        // v384: 形状随公式自动调整大小(未旋转时);居中/右对齐保持对应基准不动
        if sh.position.rotation.unwrap_or(0.0).abs() < 0.5 {
            let tb = &sh.text_body;
            let pad_w = tb.ins_l.unwrap_or(9.14) + tb.ins_r.unwrap_or(9.14);
            let pad_h = tb.ins_t.unwrap_or(4.57) + tb.ins_b.unwrap_or(4.57);
            let (nw, nh) = (fw + pad_w, fh + pad_h);
            let (ox, oy) = sh.position.offset;
            let ow = sh.position.extent.0;
            let dx = match algn {
                Some(roe_model::style::Alignment::Center) => (ow - nw) / 2.0,
                Some(roe_model::style::Alignment::Right) => ow - nw,
                _ => 0.0,
            };
            sh.position.offset = (ox + dx, oy);
            sh.position.extent = (nw, nh);
        }
        Ok(format!("{{\"latex\":{},\"font_pt\":{}}}", json_str(&latex), pt))
    });
    to_ptr("roe_impress_formula_set", res)
}

/// 在幻灯片上新建一个只含公式的文本形状(不换行、无填充)。返回新形状 id,失败 -1。
#[no_mangle]
pub extern "C" fn roe_impress_formula_insert(
    handle: u64,
    slide_idx: u32,
    x: f32,
    y: f32,
    latex_utf8: *const u8,
    latex_len: u32,
) -> i32 {
    use roe_model::impress::{ShapeGeometry, TextAnchor, TextAutofit, TextBodyProps, TextVert};
    let latex = match read_utf8(latex_utf8, latex_len) {
        Ok(s) => s,
        Err(m) => {
            set_last_error(format!("roe_impress_formula_insert: {m}"));
            return -1;
        }
    };
    let formula = match build_formula(&latex, DEFAULT_PT) {
        Ok(f) => f,
        Err(m) => {
            set_last_error(format!("roe_impress_formula_insert: {m}"));
            return -1;
        }
    };
    // 形状尺寸 = 公式尺寸 + 渲染器默认内边距(左右各 9.14pt、上下各 4.57pt),与 set 一致
    let w = formula.width_pt + 18.28;
    let h = formula.height_pt + formula.depth_pt + 9.14;
    let result = handle::with_entry(handle, |entry| {
        let RoeDocument::Impress(pres) = &mut entry.doc else {
            return Err("非 Impress 文档".to_string());
        };
        let slide = pres
            .slides
            .get_mut(slide_idx as usize)
            .ok_or_else(|| format!("slide_idx={slide_idx} 越界"))?;
        let next_id = slide.shapes.iter().map(|sh| sh.id).max().unwrap_or(0) + 1;
        let run = Run {
            text: MARK.to_string(),
            formula: Some(formula),
            font_size: Some(DEFAULT_PT),
            ..Default::default()
        };
        let para = Paragraph { runs: vec![run], ..Default::default() };
        slide.shapes.push(Shape {
            id: next_id,
            geometry: ShapeGeometry::Rect,
            position: roe_model::common::Transform::from_rect(x, y, w, h),
            style: roe_model::common::ShapeStyle {
                fill: Some(roe_model::common::FillStyle::None),
                stroke: None,
                ..Default::default()
            },
            content: ShapeContent::Text(vec![para]),
            text_body: TextBodyProps {
                autofit: TextAutofit::NoAutofit,
                wrap: false,
                anchor: TextAnchor::Top,
                ins_l: None,
                ins_r: None,
                ins_t: None,
                ins_b: None,
                vert: TextVert::Horizontal,
                lst_style_xml: None,
            },
            placeholder: None,
            st_cxn: None,
            end_cxn: None,
        });
        Ok(next_id)
    });
    match result {
        None => {
            set_last_error("roe_impress_formula_insert: 无效句柄".to_string());
            -1
        }
        Some(Err(m)) => {
            set_last_error(format!("roe_impress_formula_insert: {m}"));
            -1
        }
        Some(Ok(id)) => id as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frm(latex: &str) -> Run {
        Run { text: MARK.to_string(), formula: Some(build_formula(latex, 18.0).unwrap()), ..Default::default() }
    }
    fn txt(s: &str) -> Run {
        Run { text: s.to_string(), ..Default::default() }
    }

    #[test]
    fn single_formula_detected() {
        let ps = vec![Paragraph { runs: vec![frm("a=b"), txt("  ")], ..Default::default() }];
        assert_eq!(find_single_formula(&ps), Some((0, 0)));
    }

    #[test]
    fn mixed_or_double_is_not_formula_shape() {
        let mixed = vec![Paragraph { runs: vec![txt("hi"), frm("a")], ..Default::default() }];
        assert_eq!(find_single_formula(&mixed), None);
        let two = vec![Paragraph { runs: vec![frm("a"), frm("b")], ..Default::default() }];
        assert_eq!(find_single_formula(&two), None);
        let none = vec![Paragraph { runs: vec![txt("x")], ..Default::default() }];
        assert_eq!(find_single_formula(&none), None);
    }

    #[test]
    fn build_formula_sets_base_pt() {
        let f = build_formula(r"\frac{a}{b}", 24.0).unwrap();
        assert_eq!(f.base_pt, 24.0);
        assert!(f.width_pt > 0.0);
        assert!(build_formula("  ", 18.0).is_err());
    }

    fn make_handle() -> u64 {
        use roe_model::impress::{Presentation, Slide};
        let pres = Presentation {
            styles: roe_model::style::StyleRegistry::default(),
            slide_size: (960.0, 540.0),
            slides: vec![Slide { hidden: false,
                layout_idx: None,
                shapes: vec![],
                master_idx: None,
                animation_tree: Default::default(),
                transition: None,
                notes: None,
                background: None,
                layout_shapes: vec![],
            }],
            master_slides: vec![],
            theme_colors: Default::default(),
            default_text_style: Default::default(),
        };
        handle::insert(handle::DocumentEntry {
            doc: RoeDocument::Impress(pres),
            snapshot: None,
            is_shadow: false,
            events: std::collections::VecDeque::new(),
            animation: std::collections::HashMap::new(),
            writer_layout_cache: None,
            writer_font_registry: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            writer_options: Default::default(),
            impress_font_registry: None,
            writer_parley_font_context: None,
            calc_engine: None,
            pending_comment_hits: Vec::new(),
        })
    }

    fn take(ptr: *mut c_char) -> Option<String> {
        if ptr.is_null() {
            return None;
        }
        Some(unsafe { CString::from_raw(ptr) }.into_string().unwrap())
    }

    fn base_pt_of(h: u64, id: u32) -> f32 {
        with_shape(h, 0, id, |sh| {
            let ShapeContent::Text(ps) = &sh.content else { return Err("x".to_string()) };
            let (pi, ri) = find_single_formula(ps).ok_or("y".to_string())?;
            Ok(ps[pi].runs[ri].formula.as_ref().unwrap().base_pt)
        })
        .unwrap()
    }

    #[test]
    fn e2e_insert_get_set() {
        let h = make_handle();
        let l1 = "a=b";
        let id = roe_impress_formula_insert(h, 0, 10.0, 20.0, l1.as_ptr(), l1.len() as u32);
        assert!(id > 0, "insert 应成功");
        let id = id as u32;

        let g = take(roe_impress_formula_get(h, 0, id)).expect("get 应成功");
        let v: serde_json::Value = serde_json::from_str(&g).unwrap();
        assert_eq!(v["latex"].as_str().unwrap(), "a=b");
        assert_eq!(v["font_pt"].as_f64().unwrap(), 18.0);

        let l2 = r"\frac{a}{b}";
        assert!(take(roe_impress_formula_set(h, 0, id, l2.as_ptr(), l2.len() as u32)).is_some());
        let g = take(roe_impress_formula_get(h, 0, id)).unwrap();
        let v: serde_json::Value = serde_json::from_str(&g).unwrap();
        assert_eq!(v["latex"].as_str().unwrap(), r"\frac{a}{b}");
        assert_eq!(base_pt_of(h, id), 18.0);

        // 空公式被拒绝,模型不变
        let e = " ";
        assert!(take(roe_impress_formula_set(h, 0, id, e.as_ptr(), e.len() as u32)).is_none());
        let g = take(roe_impress_formula_get(h, 0, id)).unwrap();
        assert!(g.contains("frac"));
    }

    fn rect_of(h: u64, id: u32) -> ((f32, f32), (f32, f32)) {
        with_shape(h, 0, id, |sh| Ok((sh.position.offset, sh.position.extent))).unwrap()
    }

    #[test]
    fn set_resizes_shape_and_keeps_anchor() {
        let h = make_handle();
        let l1 = "a=b";
        let id = roe_impress_formula_insert(h, 0, 10.0, 20.0, l1.as_ptr(), l1.len() as u32) as u32;
        let (o1, e1) = rect_of(h, id);

        // 左对齐:换更长的公式,宽度变大,左上角不动
        let l2 = "a=b+c+d+e+f";
        assert!(take(roe_impress_formula_set(h, 0, id, l2.as_ptr(), l2.len() as u32)).is_some());
        let (o2, e2) = rect_of(h, id);
        assert!(e2.0 > e1.0, "宽度应变大: {} -> {}", e1.0, e2.0);
        assert_eq!(o1, o2);

        // 居中:换更短的公式,中心点不动
        with_shape(h, 0, id, |sh| {
            let ShapeContent::Text(ps) = &mut sh.content else { return Err("x".to_string()) };
            ps[0].alignment = Some(roe_model::style::Alignment::Center);
            Ok(())
        })
        .unwrap();
        let c_before = o2.0 + e2.0 / 2.0;
        let l3 = "a";
        assert!(take(roe_impress_formula_set(h, 0, id, l3.as_ptr(), l3.len() as u32)).is_some());
        let (o3, e3) = rect_of(h, id);
        assert!(e3.0 < e2.0);
        assert!(((o3.0 + e3.0 / 2.0) - c_before).abs() < 0.01);
    }

    #[test]
    fn get_on_plain_textbox_fails() {
        let h = make_handle();
        let id = crate::impress_text_edit::roe_impress_insert_textbox(h, 0, 0.0, 0.0, 100.0, 50.0, false);
        assert!(id > 0);
        assert!(take(roe_impress_formula_get(h, 0, id as u32)).is_none());
    }

    #[test]
    fn json_escape() {
        assert_eq!(json_str("a\\b\"c"), "\"a\\\\b\\\"c\"");
    }
}
