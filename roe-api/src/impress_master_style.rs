//! v405 F: 母版文字样式修改(roe 端纯函数)。
//! 改 MasterSlide.tx_styles_xml,并按"当前值等于旧继承值才改"同步已固化的
//! 幻灯片/版式/母版占位符的 hint_style 与 run。分类规则同解析期:
//! title/ctrTitle 走 Title,其余走 Body;Other 不同步。

use crate::impress_master::v320i_run;
use roe_model::common::Color;
use roe_model::impress::{Presentation, Shape, ShapeContent};
use roe_model::style::Alignment;
use roe_parser::ooxml::tx_styles::{default_tx_styles_xml, read_level, set_level_or_default, LevelStyle, TxCat};

fn f32_eq(a: Option<f32>, b: Option<f32>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => (x - y).abs() < 0.01,
        _ => false,
    }
}
fn col_eq(a: Option<Color>, b: Option<Color>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.r == y.r && x.g == y.g && x.b == y.b && x.a == y.a,
        _ => false,
    }
}
fn al_eq(a: Option<Alignment>, b: Option<Alignment>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => std::mem::discriminant(&x) == std::mem::discriminant(&y),
        _ => false,
    }
}

fn parse_algn(s: &str) -> Option<Alignment> {
    match s {
        "l" => Some(Alignment::Left),
        "ctr" => Some(Alignment::Center),
        "r" => Some(Alignment::Right),
        "just" => Some(Alignment::Justify),
        _ => None,
    }
}

fn resolve_font(f: &Option<String>) -> Option<String> {
    match f {
        Some(s) if !s.starts_with('+') && !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

/// "RRGGBB" 或 "@slot"(逻辑槽位,经母版 color_map 归一,规则同 normalize_scheme_color_slot)
fn resolve_color(pres: &Presentation, mi: usize, s: &str) -> Option<Color> {
    if let Some(slot) = s.strip_prefix('@') {
        let mapped: &str = match pres.master_slides.get(mi).and_then(|m| m.color_map.as_ref()).and_then(|c| c.get(slot)) {
            Some(m) => m.as_str(),
            None => match slot {
                "bg1" => "lt1",
                "tx1" => "dk1",
                "bg2" => "lt2",
                "tx2" => "dk2",
                o => o,
            },
        };
        return pres.theme_colors.get(mapped).copied();
    }
    if s.len() == 6 && s.is_ascii() {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        return Some(Color { r, g, b, a: 255 });
    }
    None
}

struct Sync {
    force_hint: bool,
    lvl0: usize,
    title: bool,
    sz: Option<(Option<f32>, f32)>,
    b: Option<(Option<bool>, bool)>,
    i: Option<(Option<bool>, bool)>,
    font: Option<(Option<String>, Option<String>)>,
    color: Option<(Option<Color>, Option<Color>)>,
    algn: Option<(Option<Alignment>, Option<Alignment>)>,
}

fn sync_shape(sh: &mut Shape, sy: &Sync) -> usize {
    let ty = match sh.placeholder.as_ref() {
        Some(p) => p.ph_type.clone().unwrap_or_default(),
        None => return 0,
    };
    let is_title = ty == "title" || ty == "ctrTitle";
    if is_title != sy.title {
        return 0;
    }
    let mut n = 0usize;
    if sy.lvl0 == 0 {
        if let Some(h) = sh.placeholder.as_mut().and_then(|p| p.hint_style.as_mut()) {
            if let Some((old, new)) = &sy.sz {
                if sy.force_hint || f32_eq(h.font_size, *old) { h.font_size = Some(*new); n += 1; }
            }
            if let Some((old, new)) = &sy.b {
                if sy.force_hint || h.bold == *old { h.bold = Some(*new); n += 1; }
            }
            if let Some((old, new)) = &sy.i {
                if sy.force_hint || h.italic == *old { h.italic = Some(*new); n += 1; }
            }
            if let Some((old, new)) = &sy.font {
                if sy.force_hint || h.font_family == *old { h.font_family = new.clone(); n += 1; }
            }
            if let Some((old, new)) = &sy.color {
                if sy.force_hint || col_eq(h.color, *old) { h.color = *new; n += 1; }
            }
            if let Some((old, new)) = &sy.algn {
                if sy.force_hint || al_eq(h.algn, *old) { h.algn = *new; n += 1; }
            }
        }
    }
    if let ShapeContent::Text(paras) = &mut sh.content {
        for p in paras.iter_mut() {
            if p.lvl.unwrap_or(0).min(9) as usize != sy.lvl0 {
                continue;
            }
            if let Some((old, new)) = &sy.algn {
                if al_eq(p.alignment, *old) { p.alignment = *new; n += 1; }
            }
            for r in p.runs.iter_mut() {
                if let Some((old, new)) = &sy.sz {
                    if f32_eq(r.font_size, *old) { r.font_size = Some(*new); n += 1; }
                }
                if let Some((old, new)) = &sy.b {
                    if r.bold == *old { r.bold = Some(*new); n += 1; }
                }
                if let Some((old, new)) = &sy.i {
                    if r.italic == *old { r.italic = Some(*new); n += 1; }
                }
                if let Some((old, new)) = &sy.font {
                    if r.font_family == *old { r.font_family = new.clone(); n += 1; }
                }
                if let Some((old, new)) = &sy.color {
                    if col_eq(r.color, *old) { r.color = *new; n += 1; }
                }
            }
        }
    }
    n
}

/// 改母版 mi 的 cat/lvl(1..=9)样式,返回同步改动的字段数。
pub(crate) fn apply_master_style(
    pres: &mut Presentation,
    mi: usize,
    cat: TxCat,
    lvl: u8,
    p: &LevelStyle,
) -> Result<usize, String> {
    let old_xml = pres.master_slides.get(mi).ok_or_else(|| format!("master_idx={mi} missing"))?.tx_styles_xml.clone();
    let new_xml = set_level_or_default(old_xml.as_deref(), cat, lvl, p).ok_or_else(|| "set_level failed".to_string())?;
    let old_ls = match &old_xml {
        Some(x) if x.contains("<p:txStyles") => read_level(x, cat, lvl),
        _ => LevelStyle::default(),
    };
    // 注意:默认模板(None)时 old_ls 全 None,hint 走 force 覆盖
    let _ = default_tx_styles_xml; // 仅为明确依赖关系
    let sy = Sync {
        force_hint: true,
        lvl0: (lvl - 1) as usize,
        title: matches!(cat, TxCat::Title),
        sz: p.sz.map(|v| (old_ls.sz, v)),
        b: p.b.map(|v| (old_ls.b, v)),
        i: p.i.map(|v| (old_ls.i, v)),
        font: p.font.as_ref().map(|f| (resolve_font(&old_ls.font), resolve_font(&Some(f.clone())))),
        color: p.color.as_ref().map(|c| {
            let old = old_ls.color.as_deref().and_then(|s| resolve_color(pres, mi, s));
            (old, resolve_color(pres, mi, c))
        }),
        algn: p.algn.as_ref().map(|a| (old_ls.algn.as_deref().and_then(parse_algn), parse_algn(a))),
    };
    let mut n = 0usize;
    if !matches!(cat, TxCat::Other) {
        for sh in pres.master_slides[mi].shapes.iter_mut() {
            n += sync_shape(sh, &sy);
        }
        for l in pres.master_slides[mi].layouts.iter_mut() {
            for sh in l.shapes.iter_mut() {
                n += sync_shape(sh, &sy);
            }
        }
        for s in pres.slides.iter_mut() {
            if s.master_idx.unwrap_or(0) != mi {
                continue;
            }
            for sh in s.shapes.iter_mut() {
                n += sync_shape(sh, &sy);
            }
        }
    }
    pres.master_slides[mi].tx_styles_xml = Some(new_xml);
    Ok(n)
}

/// 母版文字样式:一次改一个字段。cat 0=title 1=body 2=other;lvl 1..=9;
/// field: sz(pt)/b/i(0|1)/font/color(RRGGBB 或 @slot)/algn(l|ctr|r|just)。
/// 成功返回同步改动的字段数,失败 -1(原因见 last_error)。
#[no_mangle]
pub extern "C" fn roe_impress_master_style_set(
    handle: u64,
    master_idx: u32,
    cat: u32,
    lvl: u32,
    field: *const std::os::raw::c_char,
    value: *const std::os::raw::c_char,
) -> i32 {
    use crate::error::set_last_error;
    const NAME: &str = "roe_impress_master_style_set";
    if field.is_null() || value.is_null() {
        set_last_error(format!("{NAME}: null arg"));
        return -1;
    }
    let field = unsafe { std::ffi::CStr::from_ptr(field) }.to_string_lossy().to_string();
    let value = unsafe { std::ffi::CStr::from_ptr(value) }.to_string_lossy().trim().to_string();
    let cat = match cat { 0 => TxCat::Title, 1 => TxCat::Body, 2 => TxCat::Other, _ => {
        set_last_error(format!("{NAME}: bad cat {cat}"));
        return -1;
    } };
    if !(1..=9).contains(&lvl) {
        set_last_error(format!("{NAME}: bad lvl {lvl}"));
        return -1;
    }
    let mut p = LevelStyle::default();
    match field.as_str() {
        "sz" => match value.parse::<f32>() {
            Ok(v) if v > 0.0 && v <= 999.0 => p.sz = Some(v),
            _ => { set_last_error(format!("{NAME}: bad sz")); return -1; }
        },
        "b" | "i" => {
            let v = match value.as_str() { "1" => true, "0" => false, _ => {
                set_last_error(format!("{NAME}: bad bool"));
                return -1;
            } };
            if field == "b" { p.b = Some(v) } else { p.i = Some(v) }
        }
        "font" => {
            if value.is_empty() { set_last_error(format!("{NAME}: empty font")); return -1; }
            p.font = Some(value);
        }
        "color" => {
            let ok = value.strip_prefix('@').map(|x| !x.is_empty()).unwrap_or(false)
                || (value.len() == 6 && value.chars().all(|c| c.is_ascii_hexdigit()));
            if !ok { set_last_error(format!("{NAME}: bad color")); return -1; }
            p.color = Some(value);
        }
        "algn" => {
            if !matches!(value.as_str(), "l" | "ctr" | "r" | "just") {
                set_last_error(format!("{NAME}: bad algn"));
                return -1;
            }
            p.algn = Some(value);
        }
        _ => { set_last_error(format!("{NAME}: bad field")); return -1; }
    }
    let mut n: i32 = -1;
    let r = v320i_run(handle, NAME, |pres| {
        n = apply_master_style(pres, master_idx as usize, cat, lvl as u8, &p)? as i32;
        Ok(())
    });
    if r.is_some() { n } else { -1 }
}

#[cfg(test)]
mod tests_v405_master_style {
    use super::*;
    use roe_model::common::{ShapeGeometry, ShapeStyle, Transform};
    use roe_model::impress::{
        MasterSlide, PlaceholderHintStyle, PlaceholderInfo, Slide, TextBodyProps,
    };
    use roe_model::writer::{Paragraph, Run};

    fn run(sz: Option<f32>) -> Run {
        Run { text: "x".to_string(), font_size: sz, ..Default::default() }
    }

    fn ph(id: u32, ty: &str, hint_sz: Option<f32>, run_sz: Option<f32>) -> Shape {
        Shape {
            id,
            geometry: ShapeGeometry::Rect,
            position: Transform::from_rect(10.0, 20.0, 200.0, 80.0),
            style: ShapeStyle { fill: None, stroke: None, ..Default::default() },
            content: ShapeContent::Text(vec![Paragraph { runs: vec![run(run_sz)], ..Default::default() }]),
            text_body: TextBodyProps::default(),
            placeholder: Some(PlaceholderInfo {
                ph_type: Some(ty.to_string()),
                index: Some(0),
                hint_style: Some(PlaceholderHintStyle { font_size: hint_sz, ..Default::default() }),
                hint_text: None,
            }),
            st_cxn: None,
            end_cxn: None,
        }
    }

    fn build(xml: Option<String>, shapes: Vec<Shape>) -> Presentation {
        let master = MasterSlide {
            theme_xml: None,
            tx_styles_xml: xml,
            layouts: vec![],
            color_map: None,
            raw_ext: None,
            name: "m".to_string(),
            shapes: vec![],
            background: None,
        };
        let slide = Slide {
            hidden: false,
            layout_idx: None,
            shapes,
            master_idx: Some(0),
            animation_tree: Default::default(),
            transition: None,
            notes: None,
            background: None,
            layout_shapes: Vec::new(),
        };
        Presentation {
            styles: Default::default(),
            slide_size: (720.0, 540.0),
            slides: vec![slide],
            master_slides: vec![master],
            theme_colors: Default::default(),
            default_text_style: Default::default(),
        }
    }

    fn hint(p: &Presentation, id: u32) -> Option<f32> {
        p.slides[0].shapes.iter().find(|s| s.id == id).unwrap().placeholder.as_ref().unwrap().hint_style.as_ref().unwrap().font_size
    }
    fn rsz(p: &Presentation, id: u32) -> Option<f32> {
        match &p.slides[0].shapes.iter().find(|s| s.id == id).unwrap().content {
            ShapeContent::Text(ps) => ps[0].runs[0].font_size,
            _ => None,
        }
    }

    #[test]
    fn v405_master_style_sync_inherited_only() {
        // 母版 title lvl1 = 44pt;2: 继承 44 的占位符;3: 用户手改 33;4: body 不应变
        let shapes = vec![
            ph(2, "title", Some(44.0), Some(44.0)),
            ph(3, "title", Some(33.0), Some(30.0)),
            ph(4, "body", Some(28.0), Some(28.0)),
        ];
        let mut prs = build(Some(default_tx_styles_xml()), shapes);
        let p = LevelStyle { sz: Some(50.0), ..Default::default() };
        let n = apply_master_style(&mut prs, 0, TxCat::Title, 1, &p).expect("apply 失败");
        assert_eq!(hint(&prs, 2), Some(50.0));
        assert_eq!(rsz(&prs, 2), Some(50.0));
        assert_eq!(hint(&prs, 3), Some(33.0), "手改的 hint 不应变");
        assert_eq!(rsz(&prs, 3), Some(30.0), "手改的 run 不应变");
        assert_eq!(hint(&prs, 4), Some(28.0), "body 不应受 title 影响");
        assert_eq!(rsz(&prs, 4), Some(28.0));
        assert_eq!(n, 2, "应只改 2 个字段");
        let x = prs.master_slides[0].tx_styles_xml.clone().unwrap();
        assert_eq!(read_level(&x, TxCat::Title, 1).sz, Some(50.0));
    }

    #[test]
    fn v405_master_style_default_template_forces_hint() {
        // 默认模板:tx_styles_xml=None,hint 为写死的 60,应被覆盖;并生成 txStyles
        let mut prs = build(None, vec![ph(2, "title", Some(60.0), None)]);
        let p = LevelStyle { sz: Some(40.0), ..Default::default() };
        apply_master_style(&mut prs, 0, TxCat::Title, 1, &p).expect("apply 失败");
        assert_eq!(hint(&prs, 2), Some(40.0));
        let x = prs.master_slides[0].tx_styles_xml.clone().expect("应生成 txStyles");
        assert_eq!(read_level(&x, TxCat::Title, 1).sz, Some(40.0));
    }

    #[test]
    fn v405_master_style_other_and_bad_args() {
        let mut prs = build(Some(default_tx_styles_xml()), vec![ph(2, "title", Some(44.0), Some(44.0))]);
        let p = LevelStyle { sz: Some(10.0), ..Default::default() };
        apply_master_style(&mut prs, 0, TxCat::Other, 1, &p).expect("other 应成功");
        assert_eq!(hint(&prs, 2), Some(44.0), "Other 不同步占位符");
        assert!(apply_master_style(&mut prs, 5, TxCat::Title, 1, &p).is_err());
        assert!(apply_master_style(&mut prs, 0, TxCat::Title, 10, &p).is_err());
    }
}
