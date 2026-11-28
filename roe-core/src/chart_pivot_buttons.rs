//! 透视图字段按钮叠加层(Excel 图上的 Summe/Jahre/KW 灰色胶囊)。
//! 图表是一体成型的,没有外层大矩形,所以给按钮预留上下两条带,把图缩进去画:
//!   外层 svg(w x h) = 背景 + <g transform=translate(0,上带高)>内层图(高=h-上带-下带)</g> + 按钮层。
//! 上带:筛选/值字段(左,横排)、图例字段(右,图例不在底部时)。
//! 下带:轴字段(左)、图例字段(右,图例在底部时)。
//! 命中矩形为外层整图坐标(逻辑 px)。
use crate::chart_render::chart_model_to_svg;
use roe_model::impress::{ChartModel, LegendPos};
use roe_model::calc::{PivotMeta, Workbook};

const BTN_H: f32 = 16.0;
const BAND_H: f32 = 24.0;
const GAP: f32 = 3.0;
const MARGIN: f32 = 8.0;
const BTN_PAD: f32 = 24.0;
const BTN_MIN_W: f32 = 30.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PivotButtons {
    pub filters: Vec<String>,
    pub values: Vec<String>,
    pub axis: Vec<String>,
    pub legend: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PivotButtonZone { Filter, Value, Axis, Legend }

impl PivotButtonZone {
    pub fn as_str(&self) -> &'static str {
        match self {
            PivotButtonZone::Filter => "filter",
            PivotButtonZone::Value => "value",
            PivotButtonZone::Axis => "axis",
            PivotButtonZone::Legend => "legend",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PivotButtonHit {
    pub zone: PivotButtonZone,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn text_w(s: &str) -> f32 {
    s.chars().map(|c| if (c as u32) >= 0x2E80 { 9.0 } else { 5.0 }).sum()
}

fn btn_w(s: &str) -> f32 {
    (text_w(s) + BTN_PAD).max(BTN_MIN_W)
}

fn legend_at_bottom(legend_pos: &Option<LegendPos>, show_legend: bool) -> bool {
    show_legend && matches!(legend_pos, Some(LegendPos::Bottom))
}

/// (上带高, 下带高);没有对应按钮则为 0。
pub fn bands(b: &PivotButtons, legend_pos: &Option<LegendPos>, show_legend: bool) -> (f32, f32) {
    let lb = legend_at_bottom(legend_pos, show_legend);
    let has_legend = !b.legend.is_empty();
    let top = !b.filters.is_empty() || !b.values.is_empty() || (has_legend && !lb);
    let bot = !b.axis.is_empty() || (has_legend && lb);
    (if top { BAND_H } else { 0.0 }, if bot { BAND_H } else { 0.0 })
}

pub fn layout(
    b: &PivotButtons,
    w: f32,
    h: f32,
    legend_pos: &Option<LegendPos>,
    show_legend: bool,
) -> Vec<PivotButtonHit> {
    let (top, bot) = bands(b, legend_pos, show_legend);
    let lb = legend_at_bottom(legend_pos, show_legend);
    let ty = (top - BTN_H) / 2.0;
    let by = h - bot + (bot - BTN_H) / 2.0;
    let mut out: Vec<PivotButtonHit> = Vec::new();

    // 上带左侧:筛选字段在前,值字段在后,横排
    let mut x = MARGIN;
    for (zone, list) in [(PivotButtonZone::Filter, &b.filters), (PivotButtonZone::Value, &b.values)] {
        for l in list {
            let bw = btn_w(l);
            out.push(PivotButtonHit { zone, label: l.clone(), x, y: ty, w: bw, h: BTN_H });
            x += bw + GAP;
        }
    }

    // 下带左侧:轴字段
    let mut x = MARGIN;
    for l in &b.axis {
        let bw = btn_w(l);
        out.push(PivotButtonHit { zone: PivotButtonZone::Axis, label: l.clone(), x, y: by, w: bw, h: BTN_H });
        x += bw + GAP;
    }

    // 图例字段:右对齐,图例在底部放下带,否则放上带
    if !b.legend.is_empty() {
        let k = b.legend.len() as f32;
        let total: f32 = b.legend.iter().map(|l| btn_w(l)).sum::<f32>() + GAP * (k - 1.0);
        let mut x = (w - MARGIN - total).max(MARGIN);
        let y = if lb { by } else { ty };
        for l in &b.legend {
            let bw = btn_w(l);
            out.push(PivotButtonHit { zone: PivotButtonZone::Legend, label: l.clone(), x, y, w: bw, h: BTN_H });
            x += bw + GAP;
        }
    }
    out
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn overlay_svg(hits: &[PivotButtonHit]) -> String {
    let mut s = String::new();
    for h in hits {
        let cx = h.x + h.w - 8.0;
        let cy = h.y + h.h / 2.0;
        s.push_str(&format!(
            "<g class=\"roe-pivot-btn\" data-zone=\"{}\">\
<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"#E6E6E6\" stroke=\"#A6A6A6\" stroke-width=\"0.8\"/>\
<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"9\" font-family=\"Roboto\" fill=\"#404040\">{}</text>\
<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"#595959\"/></g>",
            h.zone.as_str(), h.x, h.y, h.w, h.h,
            h.x + 5.0, h.y + 11.3, esc(&h.label),
            cx - 3.0, cy - 1.5, cx + 3.0, cy - 1.5, cx, cy + 2.0,
        ));
    }
    s
}

/// 内层 svg 里第一个满幅 rect 的 fill,作外层带状区域的底色。
fn bg_fill(body: &str) -> Option<String> {
    let i = body.find("<rect x=\"0\" y=\"0\"")?;
    let j = body[i..].find('>')? + i;
    let tag = &body[i..j];
    let k = tag.find("fill=\"")? + 6;
    let e = tag[k..].find('"')? + k;
    Some(tag[k..e].to_string())
}

/// 把内层图 svg 嵌进外层(w x h):带状区域铺底色,图放在 y=top 处,高度 inner_h。
pub fn wrap_with_bands(svg: &str, w: u32, h: u32, top: f32, _inner_h: u32, overlay: &str) -> Option<String> {
    let start = svg.find("<svg")?;
    let gt = svg[start..].find('>')? + start;
    let end = svg.rfind("</svg>")?;
    if end <= gt { return None; }
    let body = &svg[gt + 1..end];
    let bg = bg_fill(body).unwrap_or_else(|| "#FFFFFF".to_string());
    Some(format!(
        "<svg width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" xmlns=\"http://www.w3.org/2000/svg\">\
<rect x=\"0\" y=\"0\" width=\"{w}\" height=\"{h}\" fill=\"{bg}\"/>\
<g transform=\"translate(0,{top})\">{body}</g>{overlay}</svg>"
    ))
}

/// 带按钮的图:返回 (整图 svg, 命中矩形)。没有任何按钮时等同 chart_model_to_svg。
pub fn chart_model_to_svg_with_pivot_buttons(
    model: &ChartModel,
    width: u32,
    height: u32,
    b: &PivotButtons,
) -> Option<(String, Vec<PivotButtonHit>)> {
    let (top, bot) = bands(b, &model.legend_pos, model.show_legend);
    if top + bot <= 0.0 {
        return Some((chart_model_to_svg(model, width, height)?, Vec::new()));
    }
    let inner_h = (height as f32 - top - bot).max(40.0) as u32;
    let svg = chart_model_to_svg(model, width, inner_h)?;
    let hits = layout(b, width as f32, height as f32, &model.legend_pos, model.show_legend);
    let ov = overlay_svg(&hits);
    match wrap_with_bands(&svg, width, height, top, inner_h, &ov) {
        Some(s) => Some((s, hits)),
        None => Some((svg, Vec::new())),
    }
}

/// 一个字段按钮的业务描述。与 layout 的命中矩形按 (zone, label=field_name) 对应。
#[derive(Debug, Clone, PartialEq)]
pub struct PivotButtonSpec {
    pub zone: PivotButtonZone,
    pub field_name: String,
    /// 数据源 sheet 下标;找不到为 -1(此时前台不应弹筛选菜单)。
    pub source_idx: i64,
    pub selected: Vec<String>,
    pub filtered: bool,
}

/// 按 PivotMeta 生成按钮布局输入和每个按钮的业务描述(纯函数,不碰 Workbook)。
/// value 区本期前台不响应,selected 恒空。
pub fn specs_from_meta(meta: &PivotMeta, source_idx: i64) -> (PivotButtons, Vec<PivotButtonSpec>) {
    let mut b = PivotButtons::default();
    let mut specs: Vec<PivotButtonSpec> = Vec::new();

    for ff in &meta.filter_fields {
        let selected = meta
            .field_filters
            .get(&ff.name)
            .cloned()
            .unwrap_or_else(|| ff.selected_values.clone());
        let filtered = !selected.is_empty();
        b.filters.push(ff.name.clone());
        specs.push(PivotButtonSpec { zone: PivotButtonZone::Filter, field_name: ff.name.clone(), source_idx, selected, filtered });
    }
    for vf in &meta.value_fields {
        b.values.push(vf.name.clone());
        specs.push(PivotButtonSpec { zone: PivotButtonZone::Value, field_name: vf.name.clone(), source_idx, selected: Vec::new(), filtered: false });
    }
    for (zone, names, out) in [
        (PivotButtonZone::Axis, &meta.row_field_names, 0u8),
        (PivotButtonZone::Legend, &meta.col_field_names, 1u8),
    ] {
        for n in names {
            let selected = meta.field_filters.get(n).cloned().unwrap_or_default();
            let filtered = !selected.is_empty();
            if out == 0 { b.axis.push(n.clone()); } else { b.legend.push(n.clone()); }
            specs.push(PivotButtonSpec { zone, field_name: n.clone(), source_idx, selected, filtered });
        }
    }
    (b, specs)
}

/// 透视图 -> 按钮输入。chart.source.pivot 为透视结果表名;非透视图/查不到透视表返回 None。
/// 字段全空(无任何按钮)也返回 None,调用方走原渲染路径。
pub fn pivot_chart_button_specs(wb: &Workbook, chart: &ChartModel) -> Option<(PivotButtons, Vec<PivotButtonSpec>)> {
    let pname = chart.source.as_ref()?.pivot.as_ref()?;
    let meta = wb.sheets.iter().find(|s| &s.name == pname)?.pivot.as_ref()?;
    let source_idx = wb.sheets.iter().position(|s| s.name == meta.source_sheet).map(|i| i as i64).unwrap_or(-1);
    let (b, specs) = specs_from_meta(meta, source_idx);
    if specs.is_empty() { None } else { Some((b, specs)) }
}

/// 物理像素尺寸 -> 逻辑尺寸(按钮布局所用口径)。光栅化与命中矩形共用,避免取整漂移。
pub fn logical_size(width: u32, height: u32, scale: f32) -> (u32, u32) {
    let s = if scale > 0.0 { scale } else { 1.0 };
    (
        ((width as f32 / s).round() as u32).max(1),
        ((height as f32 / s).round() as u32).max(1),
    )
}

/// 与 tile 出图点同口径(pt*96/72*scale 取整)算出物理尺寸,再得逻辑尺寸,返回命中矩形。
/// 矩形为逻辑 px,相对图左上角,与 render_chart_with_pivot_buttons_rgba 返回的 hits 一致。
pub fn hits_for_chart(model: &ChartModel, scale: f32, b: &PivotButtons) -> Vec<PivotButtonHit> {
    let s = if scale > 0.0 { scale } else { 1.0 };
    let k = 96.0_f32 / 72.0_f32;
    let dst_w = (model.width_pt * k * s).round() as u32;
    let dst_h = (model.height_pt * k * s).round() as u32;
    if dst_w == 0 || dst_h == 0 {
        return Vec::new();
    }
    let (lw, lh) = logical_size(dst_w, dst_h, s);
    layout(b, lw as f32, lh as f32, &model.legend_pos, model.show_legend)
}

/// 带按钮的图 -> RGBA 像素 + 命中矩形(逻辑 px,相对图左上角)。
/// 与 chart_render::render_chart_to_rgba_scaled 同口径:按逻辑尺寸(物理/scale)出 SVG,
/// 再整体放大到 width x height 物理像素,最后画边框。无任何按钮时与原函数等价。
pub fn render_chart_with_pivot_buttons_rgba(
    model: &ChartModel,
    width: u32,
    height: u32,
    scale: f32,
    b: &PivotButtons,
) -> Option<(Vec<u8>, Vec<PivotButtonHit>)> {
    let (lw, lh) = logical_size(width, height, scale);
    let (svg, hits) = chart_model_to_svg_with_pivot_buttons(model, lw, lh, b)?;
    let mut pixmap = crate::chart_render::svg_to_pixmap_fit(&svg, width, height)?;
    crate::chart_render::draw_chart_border(&mut pixmap, width, height, model);
    Some((pixmap.data().to_vec(), hits))
}

#[cfg(test)]
mod hit_tests {
    use super::*;
    use roe_model::impress::{ChartGrouping, ChartKind};

    fn model(w_pt: f32, h_pt: f32) -> ChartModel {
        ChartModel {
            id: 1,
            kind: ChartKind::Bar,
            title: None,
            x_labels: vec![],
            series: vec![],
            x_pt: 0.0,
            y_pt: 0.0,
            width_pt: w_pt,
            height_pt: h_pt,
            show_legend: true,
            show_grid: true,
            x_axis_label: String::new(),
            y_axis_label: String::new(),
            border_color: roe_model::common::Color { r: 204, g: 204, b: 204, a: 255 },
            border_width: 1.0,
            gap_width_pct: None,
            overlap_pct: None,
            grouping: ChartGrouping::Standard,
            hole_size_pct: None,
            data_labels: Default::default(),
            slice_border_color: None,
            legend_pos: None,
            source: None,
        }
    }

    #[test]
    fn logical_size_rounds_like_render() {
        assert_eq!(logical_size(800, 600, 2.0), (400, 300));
        assert_eq!(logical_size(600, 450, 1.5), (400, 300));
        assert_eq!(logical_size(10, 10, 0.0), (10, 10));
    }

    #[test]
    fn hits_follow_logical_size_and_are_scale_stable() {
        let b = PivotButtons { values: vec!["Sum".into()], axis: vec!["KW".into()], ..Default::default() };
        let m = model(300.0, 225.0); // 400 x 300 逻辑 px
        let h1 = hits_for_chart(&m, 1.0, &b);
        let h2 = hits_for_chart(&m, 2.0, &b);
        assert_eq!(h1.len(), 2);
        assert_eq!(h1, h2);
        assert_eq!(h1, layout(&b, 400.0, 300.0, &None, true));
    }

    #[test]
    fn hits_empty_for_zero_size() {
        let b = PivotButtons { values: vec!["A".into()], ..Default::default() };
        assert!(hits_for_chart(&model(0.0, 0.0), 2.0, &b).is_empty());
    }
}

#[cfg(test)]
mod spec_tests {
    use super::*;
    use roe_model::calc::PivotFieldDef;

    #[test]
    fn specs_zones_and_selected() {
        let mut m = PivotMeta::default();
        m.filter_fields = vec![PivotFieldDef::new("Region")];
        m.value_fields = vec![PivotFieldDef::new("Sum")];
        m.row_field_names = vec!["KW".into()];
        m.col_field_names = vec!["Year".into()];
        m.field_filters.insert("KW".into(), vec!["KW 01".into()]);
        let (b, specs) = specs_from_meta(&m, 3);
        assert_eq!(b.filters, vec!["Region".to_string()]);
        assert_eq!(b.values, vec!["Sum".to_string()]);
        assert_eq!(b.axis, vec!["KW".to_string()]);
        assert_eq!(b.legend, vec!["Year".to_string()]);
        assert_eq!(specs.len(), 4);
        assert!(specs.iter().all(|s| s.source_idx == 3));
        let kw = specs.iter().find(|s| s.field_name == "KW").unwrap();
        assert_eq!(kw.zone, PivotButtonZone::Axis);
        assert!(kw.filtered && kw.selected == vec!["KW 01".to_string()]);
        let yr = specs.iter().find(|s| s.field_name == "Year").unwrap();
        assert!(!yr.filtered && yr.selected.is_empty());
        let sm = specs.iter().find(|s| s.zone == PivotButtonZone::Value).unwrap();
        assert!(sm.selected.is_empty() && !sm.filtered);
    }

    #[test]
    fn specs_empty_meta_is_empty() {
        let (b, specs) = specs_from_meta(&PivotMeta::default(), -1);
        assert_eq!(b, PivotButtons::default());
        assert!(specs.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> PivotButtons {
        PivotButtons {
            filters: vec![],
            values: vec!["Summe".into()],
            axis: vec!["KW".into()],
            legend: vec!["Jahre".into(), "Quartale".into(), "Datum".into()],
        }
    }
    fn overlap(a: &PivotButtonHit, b: &PivotButtonHit) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }
    fn check_all(hits: &[PivotButtonHit], w: f32, h: f32) {
        for a in hits {
            assert!(a.x >= 0.0 && a.y >= 0.0 && a.x + a.w <= w && a.y + a.h <= h, "越界 {:?}", a);
        }
        for i in 0..hits.len() {
            for j in (i + 1)..hits.len() {
                assert!(!overlap(&hits[i], &hits[j]), "重叠 {:?} / {:?}", hits[i], hits[j]);
            }
        }
    }

    #[test]
    fn bands_rules() {
        let none = None;
        assert_eq!(bands(&PivotButtons::default(), &none, true), (0.0, 0.0));
        assert_eq!(bands(&sample(), &Some(LegendPos::Right), true), (24.0, 24.0));
        let only_legend = PivotButtons { legend: vec!["A".into()], ..Default::default() };
        assert_eq!(bands(&only_legend, &Some(LegendPos::Bottom), true), (0.0, 24.0));
        assert_eq!(bands(&only_legend, &Some(LegendPos::Top), true), (24.0, 0.0));
        // 图例隐藏时不按底部处理
        assert_eq!(bands(&only_legend, &Some(LegendPos::Bottom), false), (24.0, 0.0));
    }

    #[test]
    fn layout_in_bands() {
        for p in [None, Some(LegendPos::Top), Some(LegendPos::Bottom), Some(LegendPos::Left), Some(LegendPos::Right)] {
            let hits = layout(&sample(), 900.0, 450.0, &p, true);
            assert_eq!(hits.len(), 5);
            check_all(&hits, 900.0, 450.0);
            let v = hits.iter().find(|h| h.zone == PivotButtonZone::Value).unwrap();
            assert_eq!((v.x, v.y), (8.0, 4.0));
            let a = hits.iter().find(|h| h.zone == PivotButtonZone::Axis).unwrap();
            assert!((a.y + a.h - 446.0).abs() < 0.01);
            let lg_y = if matches!(p, Some(LegendPos::Bottom)) { 430.0 } else { 4.0 };
            for h in hits.iter().filter(|h| h.zone == PivotButtonZone::Legend) {
                assert!((h.y - lg_y).abs() < 0.01, "图例按钮 y={}", h.y);
            }
            let last = hits.iter().filter(|h| h.zone == PivotButtonZone::Legend).last().unwrap();
            assert!((last.x + last.w - 892.0).abs() < 0.01);
        }
    }

    #[test]
    fn cjk_wider_than_ascii() {
        assert!(btn_w("销售金额") > btn_w("Sale"));
    }

    #[test]
    fn overlay_escapes() {
        let b = PivotButtons { values: vec!["A&B<".into()], ..Default::default() };
        let hits = layout(&b, 300.0, 200.0, &None, false);
        let ov = overlay_svg(&hits);
        assert!(ov.contains("A&amp;B&lt;"));
        assert!(ov.contains("data-zone=\"value\""));
    }

    #[test]
    fn wrap_nests_chart_below_top_band() {
        let inner = "<svg width=\"100\" height=\"76\" viewBox=\"0 0 100 76\" xmlns=\"http://www.w3.org/2000/svg\"><rect x=\"0\" y=\"0\" width=\"100\" height=\"76\" fill=\"#123456\"/></svg>";
        let out = wrap_with_bands(inner, 100, 100, 24.0, 76, "<g id=\"ov\"/>").unwrap();
        assert!(out.starts_with("<svg width=\"100\" height=\"100\""));
        assert!(out.contains("<g transform=\"translate(0,24)\">"));
        assert!(out.contains("fill=\"#123456\""));
        assert!(out.find("<g id=\"ov\"/>").unwrap() > out.find("translate(0,24)").unwrap());
        assert!(out.ends_with("</svg>"));
        assert_eq!(out.matches("</svg>").count(), 1);
    }

    #[test]
    fn empty_buttons_no_bands() {
        let hits = layout(&PivotButtons::default(), 300.0, 200.0, &None, true);
        assert!(hits.is_empty());
    }
}
