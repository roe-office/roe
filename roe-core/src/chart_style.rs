//! 图表格式补丁的共享解析与应用(C-ABI roe_set_chart_style 与 Rhai set_chart_style 共用)。
//! 先把整个 JSON 解析成补丁,全部合法才写入,任一字段非法则一个字段都不改。

use roe_model::common::Color;
use roe_model::impress::{ChartGrouping, ChartKind, ChartModel, ChartSource, LegendPos};
use roe_model::stat_chart::StatChartModel;
use serde_json::{Map, Value};

pub const STYLE_KEYS: &[&str] = &[
    "kind", "title", "show_legend", "show_grid", "x_axis_label", "y_axis_label",
    "border_color", "border_width", "grouping", "show_val",
    "gap_width_pct", "overlap_pct", "hole_size_pct", "legend_pos", "source",
];
pub const STAT_STYLE_KEYS: &[&str] = &["title", "show_legend", "show_grid", "legend_pos"];
pub const KINDS: &[&str] = &[
    "Bar", "HorizontalBar", "Line", "Pie", "Scatter", "Radar", "Area", "Doughnut", "Stock",
];
pub const GROUPINGS: &[&str] = &["Standard", "Stacked", "PercentStacked"];
pub const LEGEND_POSS: &[&str] = &["Top", "Bottom", "Left", "Right"];

fn parse_hex(s: &str) -> Option<Color> {
    let h = s.strip_prefix('#').unwrap_or(s);
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(Color { r, g, b, a: 255 })
}

fn as_obj(v: &Value) -> Result<&Map<String, Value>, String> {
    v.as_object().ok_or_else(|| "style_json 必须是 JSON 对象".to_string())
}

fn check_keys(obj: &Map<String, Value>, allowed: &[&str], reject: bool) -> Result<(), String> {
    if reject {
        for k in obj.keys() {
            if !allowed.contains(&k.as_str()) {
                return Err(format!("未知键 {:?};合法键: {}", k, allowed.join(", ")));
            }
        }
    }
    Ok(())
}

fn get_bool(obj: &Map<String, Value>, key: &str) -> Result<Option<bool>, String> {
    match obj.get(key) {
        None => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(o) => Err(format!("{key} 必须是 true/false,收到 {o}")),
    }
}

fn get_string(obj: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match obj.get(key) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(o) => Err(format!("{key} 必须是字符串,收到 {o}")),
    }
}

/// title: 缺省=不改;null=清除;字符串=设置
fn get_title(obj: &Map<String, Value>) -> Result<Option<Option<String>>, String> {
    match obj.get("title") {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(s)) => Ok(Some(Some(s.clone()))),
        Some(o) => Err(format!("title 必须是字符串或 null,收到 {o}")),
    }
}

/// 数字字段: 缺省=不改;null=清除;数字=设置
fn get_num_opt(obj: &Map<String, Value>, key: &str) -> Result<Option<Option<f32>>, String> {
    match obj.get(key) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() => Ok(Some(Some(n as f32))),
            _ => Err(format!("{key} 必须是有限数字或 null,收到 {v}")),
        },
    }
}

/// 图表数据源手填上限:内核刷新不截断,所以在这里卡住(与前台 extract_chart_data 的 500 行/12 系列一致)。
pub const MAX_SOURCE_DATA_ROWS: u32 = 500;
pub const MAX_SOURCE_SERIES: u32 = 12;

fn src_uint(obj: &Map<String, Value>, key: &str, max: u64) -> Result<u32, String> {
    match obj.get(key) {
        Some(Value::Number(n)) => match n.as_u64() {
            Some(x) if x <= max => Ok(x as u32),
            _ => Err(format!("source.{key} 必须是 0..={max} 的整数,收到 {n}")),
        },
        Some(o) => Err(format!("source.{key} 必须是整数,收到 {o}")),
        None => Err(format!("source 缺少字段 {key}")),
    }
}

/// source: 缺省=不改;null=清除绑定;对象=设置(0-based 含端点)。
fn get_source(obj: &Map<String, Value>) -> Result<Option<Option<ChartSource>>, String> {
    let sv = match obj.get("source") {
        None => return Ok(None),
        Some(Value::Null) => return Ok(Some(None)),
        Some(Value::Object(o)) => o,
        Some(o) => return Err(format!("source 必须是对象或 null,收到 {o}")),
    };
    let sheet = src_uint(sv, "sheet", 65_535)?;
    let r1 = src_uint(sv, "r1", 1_048_575)?;
    let r2 = src_uint(sv, "r2", 1_048_575)?;
    let c1 = src_uint(sv, "c1", 16_383)?;
    let c2 = src_uint(sv, "c2", 16_383)?;
    let header_row = match sv.get("header_row") {
        None => false,
        Some(Value::Bool(b)) => *b,
        Some(o) => return Err(format!("source.header_row 必须是 true/false,收到 {o}")),
    };
    let cat_col = match sv.get("cat_col") {
        None => true,
        Some(Value::Bool(b)) => *b,
        Some(o) => return Err(format!("source.cat_col 必须是 true/false,收到 {o}")),
    };
    if r1 > r2 || c1 > c2 {
        return Err("source 区域须满足 r1<=r2 且 c1<=c2".to_string());
    }
    let data_rows = (r2 - r1 + 1).saturating_sub(header_row as u32);
    if data_rows > MAX_SOURCE_DATA_ROWS {
        return Err(format!("source 数据行数 {data_rows} 超过上限 {MAX_SOURCE_DATA_ROWS}"));
    }
    let series = (c2 - c1 + 1).saturating_sub(cat_col as u32);
    if series > MAX_SOURCE_SERIES {
        return Err(format!("source 系列数 {series} 超过上限 {MAX_SOURCE_SERIES}"));
    }
    Ok(Some(Some(ChartSource { sheet, r1, c1, r2, c2, header_row, cat_col, pivot: None })))
}

/// 对普通图应用格式补丁。reject_unknown=true 时未知键报错。
pub fn apply_chart_style(m: &mut ChartModel, v: &Value, reject_unknown: bool) -> Result<(), String> {
    let obj = as_obj(v)?;
    check_keys(obj, STYLE_KEYS, reject_unknown)?;

    let kind = match obj.get("kind") {
        None => None,
        Some(Value::String(s)) => Some(match s.as_str() {
            "Bar" => ChartKind::Bar,
            "HorizontalBar" => ChartKind::HorizontalBar,
            "Line" => ChartKind::Line,
            "Pie" => ChartKind::Pie,
            "Scatter" => ChartKind::Scatter,
            "Radar" => ChartKind::Radar,
            "Area" => ChartKind::Area,
            "Doughnut" => ChartKind::Doughnut,
            "Stock" => ChartKind::Stock,
            other => return Err(format!(
                "kind={:?} 不合法,合法值(区分大小写): {}", other, KINDS.join(", "))),
        }),
        Some(o) => return Err(format!("kind 必须是字符串,收到 {o}")),
    };
    let title = get_title(obj)?;
    let show_legend = get_bool(obj, "show_legend")?;
    let show_grid = get_bool(obj, "show_grid")?;
    let x_axis_label = get_string(obj, "x_axis_label")?;
    let y_axis_label = get_string(obj, "y_axis_label")?;
    let border_color = match get_string(obj, "border_color")? {
        None => None,
        Some(s) => Some(parse_hex(&s).ok_or_else(|| format!(
            "border_color={:?} 不合法,须为 \"#RRGGBB\"", s))?),
    };
    let border_width = match obj.get("border_width") {
        None => None,
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() && n >= 0.0 => Some(n as f32),
            _ => return Err(format!("border_width 必须是非负数字,收到 {v}")),
        },
    };
    let grouping = match get_string(obj, "grouping")? {
        None => None,
        Some(s) => Some(match s.as_str() {
            "Standard" => ChartGrouping::Standard,
            "Stacked" => ChartGrouping::Stacked,
            "PercentStacked" => ChartGrouping::PercentStacked,
            other => return Err(format!(
                "grouping={:?} 不合法,合法值: {}", other, GROUPINGS.join(", "))),
        }),
    };
    let show_val = get_bool(obj, "show_val")?;
    let gap = get_num_opt(obj, "gap_width_pct")?;
    let overlap = get_num_opt(obj, "overlap_pct")?;
    let hole = get_num_opt(obj, "hole_size_pct")?;
    // legend_pos: 缺省=不改;null=清除(未指定);字符串=设置
    let legend_pos = match obj.get("legend_pos") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(s)) => Some(Some(match s.as_str() {
            "Top" => LegendPos::Top,
            "Bottom" => LegendPos::Bottom,
            "Left" => LegendPos::Left,
            "Right" => LegendPos::Right,
            other => return Err(format!(
                "legend_pos={:?} 不合法,合法值(区分大小写): {}", other, LEGEND_POSS.join(", "))),
        })),
        Some(o) => return Err(format!("legend_pos 必须是字符串或 null,收到 {o}")),
    };

    let source = get_source(obj)?;
    if source.is_some() && m.source.as_ref().map_or(false, |s| s.pivot.is_some()) {
        return Err("透视图的数据源由透视表决定,不能通过样式补丁修改或清除 source;请删除后重建".to_string());
    }

    // 全部校验通过,开始写入
    if let Some(k) = kind { m.kind = k; }
    if let Some(t) = title { m.title = t; }
    if let Some(b) = show_legend { m.show_legend = b; }
    if let Some(b) = show_grid { m.show_grid = b; }
    if let Some(s) = x_axis_label { m.x_axis_label = s; }
    if let Some(s) = y_axis_label { m.y_axis_label = s; }
    if let Some(c) = border_color { m.border_color = c; }
    if let Some(w) = border_width { m.border_width = w; }
    if let Some(g) = grouping { m.grouping = g; }
    if let Some(b) = show_val { m.data_labels.show_val = b; }
    if let Some(x) = gap { m.gap_width_pct = x; }
    if let Some(x) = overlap { m.overlap_pct = x; }
    if let Some(x) = hole { m.hole_size_pct = x; }
    if let Some(x) = legend_pos { m.legend_pos = x; }
    if let Some(x) = source { m.source = x; }
    Ok(())
}

/// 对统计图(chartEx)应用格式补丁:只认 title/show_legend/show_grid。
pub fn apply_stat_chart_style(m: &mut StatChartModel, v: &Value, reject_unknown: bool) -> Result<(), String> {
    let obj = as_obj(v)?;
    if reject_unknown {
        for k in obj.keys() {
            if !STAT_STYLE_KEYS.contains(&k.as_str()) {
                return Err(format!(
                    "统计图(直方/箱线/瀑布/漏斗/旭日/树状)只支持 {},不支持 {:?}",
                    STAT_STYLE_KEYS.join(", "), k));
            }
        }
    }
    let title = get_title(obj)?;
    let show_legend = get_bool(obj, "show_legend")?;
    let show_grid = get_bool(obj, "show_grid")?;
    // legend_pos: 缺省=不改;null=清除(存盘时默认 t);字符串 Top/Bottom/Left/Right 存为 t/b/l/r
    let legend_pos = match obj.get("legend_pos") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(s)) => Some(Some(match s.as_str() {
            "Top" => "t", "Bottom" => "b", "Left" => "l", "Right" => "r",
            other => return Err(format!(
                "legend_pos={:?} 不合法,合法值(区分大小写): {}", other, LEGEND_POSS.join(", "))),
        }.to_string())),
        Some(o) => return Err(format!("legend_pos 必须是字符串或 null,收到 {o}")),
    };
    if let Some(t) = title {
        m.title_present = t.is_some();
        m.title = t;
    }
    if let Some(b) = show_legend { m.show_legend = b; }
    if let Some(b) = show_grid { m.show_grid = b; }
    if let Some(x) = legend_pos { m.legend_pos = x; }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use roe_model::impress::DataLabels;

    fn model() -> ChartModel {
        ChartModel {
            id: 1, kind: ChartKind::Bar, title: None, x_labels: vec![], series: vec![],
            x_pt: 0.0, y_pt: 0.0, width_pt: 300.0, height_pt: 300.0,
            show_legend: true, show_grid: true,
            x_axis_label: String::new(), y_axis_label: String::new(),
            border_color: Color { r: 0xcc, g: 0xcc, b: 0xcc, a: 255 }, border_width: 1.0,
            gap_width_pct: None, overlap_pct: None, grouping: ChartGrouping::Standard,
            hole_size_pct: None, data_labels: DataLabels::default(), slice_border_color: None, legend_pos: None, source: None,
        }
    }
    fn j(s: &str) -> Value { serde_json::from_str(s).unwrap() }

    #[test]
    fn applies_all_fields() {
        let mut m = model();
        apply_chart_style(&mut m, &j(r##"{"kind":"Line","title":"T","show_legend":false,"show_grid":false,
            "x_axis_label":"X","y_axis_label":"Y","border_color":"#ff0000","border_width":2.5,
            "grouping":"Stacked","show_val":true,"gap_width_pct":40,"overlap_pct":-10,"hole_size_pct":55}"##), true).unwrap();
        assert!(matches!(m.kind, ChartKind::Line));
        assert_eq!(m.title.as_deref(), Some("T"));
        assert!(!m.show_legend && !m.show_grid && m.data_labels.show_val);
        assert_eq!((m.x_axis_label.as_str(), m.y_axis_label.as_str()), ("X", "Y"));
        assert_eq!(m.border_color, Color { r: 255, g: 0, b: 0, a: 255 });
        assert_eq!(m.border_width, 2.5);
        assert_eq!(m.grouping, ChartGrouping::Stacked);
        assert_eq!((m.gap_width_pct, m.overlap_pct, m.hole_size_pct), (Some(40.0), Some(-10.0), Some(55.0)));
    }

    #[test]
    fn null_clears_title_and_numbers() {
        let mut m = model();
        m.title = Some("old".into());
        m.gap_width_pct = Some(10.0);
        apply_chart_style(&mut m, &j(r#"{"title":null,"gap_width_pct":null}"#), true).unwrap();
        assert!(m.title.is_none() && m.gap_width_pct.is_none());
    }

    #[test]
    fn invalid_field_changes_nothing() {
        let mut m = model();
        let e = apply_chart_style(&mut m, &j(r#"{"title":"X","show_legend":false,"kind":"Nope"}"#), true).unwrap_err();
        assert!(e.contains("Nope") && e.contains("HorizontalBar"), "got: {e}");
        assert!(m.title.is_none() && m.show_legend, "任一字段非法,整体不生效");
    }

    #[test]
    fn legend_pos_set_clear_and_invalid() {
        let mut m = model();
        apply_chart_style(&mut m, &j(r#"{"legend_pos":"Right"}"#), true).unwrap();
        assert_eq!(m.legend_pos, Some(LegendPos::Right));
        apply_chart_style(&mut m, &j(r#"{"legend_pos":null}"#), true).unwrap();
        assert_eq!(m.legend_pos, None);
        let e = apply_chart_style(&mut m, &j(r#"{"legend_pos":"right"}"#), true).unwrap_err();
        assert!(e.contains("Bottom"), "got: {e}");
        assert!(apply_chart_style(&mut m, &j(r#"{"legend_pos":5}"#), true).is_err());
    }

    fn stat_model() -> StatChartModel {
        use roe_model::stat_chart::StatChartKind;
        StatChartModel {
            kind: StatChartKind::Waterfall, title_present: false, title: None,
            show_legend: true, legend_pos: None, show_grid: true, gap_width: None,
            data: vec![], series: vec![],
        }
    }

    #[test]
    fn stat_legend_pos_set_clear_invalid() {
        let mut m = stat_model();
        apply_stat_chart_style(&mut m, &j(r#"{"legend_pos":"Right"}"#), true).unwrap();
        assert_eq!(m.legend_pos.as_deref(), Some("r"));
        apply_stat_chart_style(&mut m, &j(r#"{"legend_pos":"Bottom","show_grid":false}"#), true).unwrap();
        assert_eq!(m.legend_pos.as_deref(), Some("b"));
        assert!(!m.show_grid);
        apply_stat_chart_style(&mut m, &j(r#"{"legend_pos":null}"#), true).unwrap();
        assert!(m.legend_pos.is_none());
        m.legend_pos = Some("l".into());
        let e = apply_stat_chart_style(&mut m, &j(r#"{"legend_pos":"right","show_grid":true}"#), true).unwrap_err();
        assert!(e.contains("Bottom"), "got: {e}");
        assert_eq!(m.legend_pos.as_deref(), Some("l"));
        assert!(!m.show_grid, "非法时整体不生效");
        assert!(apply_stat_chart_style(&mut m, &j(r#"{"kind":"x"}"#), true).is_err());
    }

    #[test]
    fn kind_is_case_sensitive() {
        let mut m = model();
        assert!(apply_chart_style(&mut m, &j(r#"{"kind":"bar"}"#), false).is_err());
    }

    #[test]
    fn type_errors_are_reported() {
        for (s, key) in [
            (r#"{"show_legend":"yes"}"#, "show_legend"),
            (r#"{"border_width":"2"}"#, "border_width"),
            (r#"{"border_width":-1}"#, "border_width"),
            (r#"{"x_axis_label":5}"#, "x_axis_label"),
            (r#"{"title":5}"#, "title"),
            (r#"{"gap_width_pct":"a"}"#, "gap_width_pct"),
        ] {
            let mut m = model();
            let e = apply_chart_style(&mut m, &j(s), false).unwrap_err();
            assert!(e.contains(key), "{s} -> {e}");
        }
    }

    #[test]
    fn bad_color_and_grouping() {
        let mut m = model();
        assert!(apply_chart_style(&mut m, &j(r##"{"border_color":"red"}"##), false).is_err());
        assert!(apply_chart_style(&mut m, &j(r##"{"border_color":"#12345"}"##), false).is_err());
        assert!(apply_chart_style(&mut m, &j(r##"{"border_color":"#中文中文"}"##), false).is_err());
        let e = apply_chart_style(&mut m, &j(r#"{"grouping":"stacked"}"#), false).unwrap_err();
        assert!(e.contains("PercentStacked"), "got: {e}");
    }

    #[test]
    fn unknown_keys_rejected_only_in_strict_mode() {
        let mut m = model();
        let e = apply_chart_style(&mut m, &j(r#"{"xlabel":"a"}"#), true).unwrap_err();
        assert!(e.contains("xlabel") && e.contains("x_axis_label"), "got: {e}");
        assert!(apply_chart_style(&mut m, &j(r#"{"xlabel":"a"}"#), false).is_ok());
    }

    #[test]
    fn non_object_rejected() {
        let mut m = model();
        assert!(apply_chart_style(&mut m, &j("[1]"), false).is_err());
    }

    const SRC_OK: &str = r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":3,"c2":2,"header_row":true,"cat_col":true}}"#;

    fn pivot_model() -> ChartModel {
        let mut m = model();
        m.source = Some(ChartSource {
            sheet: 7, r1: 0, c1: 0, r2: 0, c2: 0,
            header_row: false, cat_col: true, pivot: Some("PT".to_string()),
        });
        m
    }

    #[test]
    fn pivot_chart_rejects_source_object_patch() {
        let mut m = pivot_model();
        let e = apply_chart_style(&mut m, &j(SRC_OK), true).unwrap_err();
        assert!(e.contains("透视"), "错误信息应说明原因: {e}");
        let s = m.source.as_ref().unwrap();
        assert_eq!(s.pivot.as_deref(), Some("PT"));
        assert_eq!(s.sheet, 7);
    }

    #[test]
    fn pivot_chart_rejects_source_null_patch() {
        let mut m = pivot_model();
        assert!(apply_chart_style(&mut m, &j(r#"{"source":null}"#), false).is_err());
        assert_eq!(m.source.as_ref().and_then(|s| s.pivot.as_deref()), Some("PT"));
    }

    #[test]
    fn pivot_chart_rejection_changes_nothing() {
        let mut m = pivot_model();
        let r = apply_chart_style(&mut m, &j(r#"{"title":"X","source":null}"#), true);
        assert!(r.is_err());
        assert!(m.title.is_none(), "被拒时 title 也不应被改");
    }

    #[test]
    fn pivot_chart_style_patch_without_source_keeps_pivot() {
        let mut m = pivot_model();
        apply_chart_style(&mut m, &j(r#"{"title":"T","kind":"Line"}"#), true).unwrap();
        assert_eq!(m.title.as_deref(), Some("T"));
        assert_eq!(m.source.as_ref().and_then(|s| s.pivot.as_deref()), Some("PT"));
    }

    #[test]
    fn source_set_and_clear() {
        let mut m = model();
        apply_chart_style(&mut m, &j(SRC_OK), true).unwrap();
        let s = m.source.clone().unwrap();
        assert_eq!((s.sheet, s.r1, s.c1, s.r2, s.c2, s.header_row, s.cat_col), (0, 0, 0, 3, 2, true, true));
        apply_chart_style(&mut m, &j(r#"{"title":"T"}"#), true).unwrap();
        assert!(m.source.is_some(), "缺省 source 键不改绑定");
        apply_chart_style(&mut m, &j(r#"{"source":null}"#), true).unwrap();
        assert!(m.source.is_none());
    }

    #[test]
    fn source_defaults_header_false_cat_true() {
        let mut m = model();
        apply_chart_style(&mut m, &j(r#"{"source":{"sheet":1,"r1":2,"c1":3,"r2":5,"c2":4}}"#), true).unwrap();
        let s = m.source.unwrap();
        assert!(!s.header_row && s.cat_col && s.sheet == 1);
    }

    #[test]
    fn source_row_and_series_limits() {
        let mut m = model();
        apply_chart_style(&mut m, &j(r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":500,"c2":1,"header_row":true}}"#), true).unwrap();
        let e = apply_chart_style(&mut m, &j(r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":501,"c2":1,"header_row":true}}"#), true).unwrap_err();
        assert!(e.contains("500"), "got: {e}");
        apply_chart_style(&mut m, &j(r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":499,"c2":1,"header_row":false}}"#), true).unwrap();
        assert!(apply_chart_style(&mut m, &j(r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":500,"c2":1,"header_row":false}}"#), true).is_err());
        apply_chart_style(&mut m, &j(r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":3,"c2":12}}"#), true).unwrap();
        let e = apply_chart_style(&mut m, &j(r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":3,"c2":13}}"#), true).unwrap_err();
        assert!(e.contains("12"), "got: {e}");
        apply_chart_style(&mut m, &j(r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":3,"c2":11,"cat_col":false}}"#), true).unwrap();
        assert!(apply_chart_style(&mut m, &j(r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":3,"c2":12,"cat_col":false}}"#), true).is_err());
    }

    #[test]
    fn source_invalid_values_rejected_and_nothing_changes() {
        for bad in [
            r#"{"source":{"sheet":0,"r1":3,"c1":0,"r2":1,"c2":2}}"#,
            r#"{"source":{"sheet":0,"r1":-1,"c1":0,"r2":1,"c2":2}}"#,
            r#"{"source":{"sheet":0,"r1":0.5,"c1":0,"r2":1,"c2":2}}"#,
            r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":1}}"#,
            r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":1,"c2":20000}}"#,
            r#"{"source":{"sheet":0,"r1":0,"c1":0,"r2":1,"c2":2,"header_row":"yes"}}"#,
            r#"{"source":"A1:C4"}"#,
        ] {
            let mut m = model();
            let body = format!(r#"{{"title":"X",{}"#, &bad[1..]);
            assert!(apply_chart_style(&mut m, &j(&body), true).is_err(), "应拒绝: {bad}");
            assert!(m.title.is_none() && m.source.is_none(), "任一字段非法,整体不生效: {bad}");
        }
    }

    #[test]
    fn stock_kind_accepted() {
        let mut m = model();
        apply_chart_style(&mut m, &j(r#"{"kind":"Stock"}"#), true).unwrap();
        assert!(matches!(m.kind, ChartKind::Stock));
    }
}
