// OOXML chart 解析统一实现（ROE_Chart_Parser_Unify_设计文档_v1）。
//
// 背景：xlsx.rs/pptx.rs/docx.rs 三处曾各自维护一份几乎相同的
// parse_pptx_chart_xml + 主题色解析函数，本文件是合并后的唯一实现。
// 三种宿主格式（xlsx/pptx/docx）通过各自的 relationship 指向同一种
// OOXML chart part（chartN.xml），解析这个 part 的代码理应独立于任何
// 一个宿主格式模块，故设为独立文件而非塞进某一个宿主文件里。
//
// theme_colors 类型统一为 HashMap<String, Color>（原 xlsx.rs 用
// [u8;3]，pptx.rs/docx.rs 用 Color，现以 Color 为准）。
//
// sysClr 分支采用 xlsx.rs 原有的 ROOT-069/v130 修复版本（val 属性
// 优先，lastClr 仅在 val 是未知关键字时兜底），修正 pptx.rs 原有的
// "无条件用 lastClr"落后逻辑（该逻辑与 OnlyOffice/WPS/LibreOffice
// 三方参考渲染不一致）。docx.rs 因为原本就是调用 pptx.rs 的
// parse_theme_colors，此次一并修复。

use std::collections::HashMap;
use quick_xml::events::Event;
use quick_xml::Reader;
use roe_model::common::Color;
use roe_model::impress::{ChartModel, ChartKind, ChartSeries};

// ─── 小工具（原 pptx.rs 6406/6416/6839 行迁移） ────────────────────────────

pub(crate) fn attr_str(e: &quick_xml::events::BytesStart, key: &[u8]) -> Option<String> {
    e.attributes().flatten().find_map(|a| {
        if a.key.local_name().as_ref() == key {
            a.unescape_value().ok().map(|v| v.to_string())
        } else {
            None
        }
    })
}

pub(crate) fn attr_f32(e: &quick_xml::events::BytesStart, key: &[u8]) -> Option<f32> {
    attr_str(e, key)?.parse().ok()
}

/// clrMap 槽位归一化：把 <c:ser><c:spPr><a:schemeClr val="bg1"/> 里的
/// "逻辑槽位名"（bg1/tx1/bg2/tx2/accent1-6/hlink/folHlink）转换成
/// theme_colors 表里实际存储用的"物理槽位名"（dk1/lt1/dk2/lt2/...）。
/// clr_map 来自宿主 slideMaster/slideLayout 的 <p:clrMap>（pptx 特有
/// 概念），xlsx 场景没有这个概念，调用时传空表，此函数在 miss 时走
/// 下方 4 条硬编码默认对应关系兜底，不会 panic、不会返回 None。
pub(crate) fn normalize_scheme_color_slot<'a>(slot: &'a str, clr_map: &HashMap<String, String>) -> &'a str {
    match clr_map.get(slot) {
        Some(mapped) => default_clr_map_target(mapped),
        None => match slot {
            "bg1" => "lt1",
            "tx1" => "dk1",
            "bg2" => "lt2",
            "tx2" => "dk2",
            other => other,
        },
    }
}

/// normalize_scheme_color_slot 的辅助函数：把 clr_map 里存的目标槽位名
/// （字符串）转译成 'static 生命周期的字符串 slice。clrMap 的合法目标值
/// 只有 dk1/lt1/dk2/lt2/accent1-6/hlink/folHlink 这固定 12 种
/// （OOXML ST_ColorSchemeIndex 规范）。
fn default_clr_map_target(mapped: &str) -> &'static str {
    match mapped {
        "dk1" => "dk1",
        "lt1" => "lt1",
        "dk2" => "dk2",
        "lt2" => "lt2",
        "accent1" => "accent1",
        "accent2" => "accent2",
        "accent3" => "accent3",
        "accent4" => "accent4",
        "accent5" => "accent5",
        "accent6" => "accent6",
        "hlink" => "hlink",
        "folHlink" => "folHlink",
        _ => "lt1",
    }
}

/// 解析6位十六进制颜色字符串（不带#前缀）→ Color（a固定255），失败返回黑色
fn parse_hex_color(s: &str) -> Color {
    let s = s.trim();
    if s.len() >= 6 {
        let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
        Color { r, g, b, a: 255 }
    } else {
        Color { r: 0, g: 0, b: 0, a: 255 }
    }
}

// ─── 统一后的主题色解析 ─────────────────────────────────────────────────

/// 解析 themeN.xml → HashMap<槽位名, Color>。合并自原 pptx.rs::parse_theme_colors
/// 与 xlsx.rs::read_xlsx_theme_colors，sysClr 分支采用 xlsx.rs 现有修复版本。
pub(crate) fn parse_ooxml_theme_colors(xml: &str) -> HashMap<String, Color> {
    let mut map: HashMap<String, Color> = HashMap::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut current_slot: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let local = e.local_name();
                let name = std::str::from_utf8(local.as_ref()).unwrap_or("");
                match name {
                    "dk1" | "lt1" | "dk2" | "lt2"
                    | "accent1" | "accent2" | "accent3"
                    | "accent4" | "accent5" | "accent6"
                    | "hlink" | "folHlink" => {
                        current_slot = Some(name.to_string());
                    }
                    "srgbClr" => {
                        if let Some(slot) = &current_slot {
                            if let Some(val) = attr_str(e, b"val") {
                                map.insert(slot.clone(), parse_hex_color(&val));
                            }
                        }
                    }
                    "sysClr" => {
                        // ROOT-069(v130) 修复版本（原 xlsx.rs 逻辑，本次反向
                        // 同步给 pptx/docx）：sysClr 的 val 属性
                        // ("windowText"/"window") 才是权威语义，分别对应
                        // 黑色/白色；lastClr 只是历史缓存值，仅当 val 是
                        // 未知关键字时才退化使用。经三方参考渲染
                        // （OnlyOffice/WPS/LibreOffice）比对确认此行为正确。
                        if let Some(slot) = &current_slot {
                            let mut val_attr: Option<String> = None;
                            let mut last_clr: Option<Color> = None;
                            for attr in e.attributes().flatten() {
                                match attr.key.as_ref() {
                                    b"val" => {
                                        val_attr = attr.unescape_value().ok().map(|v| v.into_owned());
                                    }
                                    b"lastClr" => {
                                        if let Ok(v) = attr.unescape_value() {
                                            last_clr = Some(parse_hex_color(&v));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            let resolved = match val_attr.as_deref() {
                                Some("windowText") => Some(Color { r: 0x00, g: 0x00, b: 0x00, a: 255 }),
                                Some("window") => Some(Color { r: 0xFF, g: 0xFF, b: 0xFF, a: 255 }),
                                _ => last_clr,
                            };
                            if let Some(c) = resolved {
                                map.insert(slot.clone(), c);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let local = e.local_name();
                let name = std::str::from_utf8(local.as_ref()).unwrap_or("");
                if matches!(name, "dk1" | "lt1" | "dk2" | "lt2"
                    | "accent1" | "accent2" | "accent3"
                    | "accent4" | "accent5" | "accent6"
                    | "hlink" | "folHlink")
                {
                    current_slot = None;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }

    // Office默认主题色补全缺失槽位
    let defaults: &[(&str, (u8, u8, u8))] = &[
        ("dk1",      (0x00, 0x00, 0x00)),
        ("lt1",      (0xFF, 0xFF, 0xFF)),
        ("dk2",      (0x1F, 0x49, 0x7D)),
        ("lt2",      (0xEE, 0xEC, 0xE1)),
        ("accent1",  (0x4F, 0x81, 0xBD)),
        ("accent2",  (0xC0, 0x50, 0x4D)),
        ("accent3",  (0x9B, 0xBB, 0x59)),
        ("accent4",  (0x80, 0x64, 0xA2)),
        ("accent5",  (0x4B, 0xAC, 0xC6)),
        ("accent6",  (0xF7, 0x96, 0x46)),
        ("hlink",    (0x00, 0x00, 0xFF)),
        ("folHlink", (0x80, 0x00, 0x80)),
    ];
    for (slot, (r, g, b)) in defaults {
        map.entry(slot.to_string()).or_insert(Color { r: *r, g: *g, b: *b, a: 255 });
    }
    map
}

// ─── 统一后的 chart XML 解析（以原 pptx.rs::parse_pptx_chart_xml 为基准） ──

/// 解析 chartN.xml → ChartModel。合并自 xlsx.rs/pptx.rs/docx.rs 三处
/// 几乎相同的 parse_pptx_chart_xml，以 pptx.rs 版本（含系列颜色解析、
/// gap_width_pct 解析）为基准。xlsx/docx 调用时 clr_map 传空表即可，
/// normalize_scheme_color_slot 对空表有安全兜底，不会 panic。
/// 一个系列的 <c:f> 引用文本(导入回填 source 用)。
pub(crate) struct SerRefs {
    pub name_f: Option<String>,
    pub cat_f: Option<String>,
    pub val_f: Option<String>,
    /// 系列含 xVal/bubbleSize 的引用(散点/气泡),不参与回填
    pub unsupported: bool,
}

/// 解析 `'My''s'!$A$2:$B$5` / `S!$B$1` → (sheet 名, r1, c1, r2, c2),均 0-based。
pub(crate) fn parse_ref(f: &str) -> Option<(String, u32, u32, u32, u32)> {
    let f = f.trim();
    let pos = f.rfind('!')?;
    let raw = &f[..pos];
    let area = &f[pos + 1..];
    let sheet = if raw.len() >= 2 && raw.starts_with('\'') && raw.ends_with('\'') {
        raw[1..raw.len() - 1].replace("''", "'")
    } else {
        raw.to_string()
    };
    fn cell(s: &str) -> Option<(u32, u32)> {
        let s = s.trim().trim_start_matches('$');
        let i = s.find(|ch: char| !ch.is_ascii_alphabetic())?;
        let (l, rest) = s.split_at(i);
        if l.is_empty() || l.len() > 3 { return None; }
        let mut c = 0u32;
        for ch in l.chars() { c = c * 26 + (ch.to_ascii_uppercase() as u32 - 'A' as u32 + 1); }
        let r: u32 = rest.trim_start_matches('$').parse().ok()?;
        if r == 0 { return None; }
        Some((r - 1, c - 1))
    }
    let mut it = area.split(':');
    let a = cell(it.next()?)?;
    let b = match it.next() { Some(s) => cell(s)?, None => a };
    if it.next().is_some() { return None; }
    Some((sheet, a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)))
}

/// 由各系列的 <c:f> 合成 ChartSource;任何不整齐/不一致都返回 None(保持字面量快照)。
pub(crate) fn source_from_refs(
    m: &ChartModel,
    refs: &[SerRefs],
    idx: &dyn Fn(&str) -> Option<u32>,
) -> Option<roe_model::impress::ChartSource> {
    if !matches!(m.kind, ChartKind::Bar | ChartKind::HorizontalBar | ChartKind::Line
        | ChartKind::Area | ChartKind::Radar | ChartKind::Pie | ChartKind::Doughnut) {
        return None;
    }
    if refs.is_empty() || refs.len() != m.series.len() || refs.iter().any(|r| r.unsupported) {
        return None;
    }
    let mut vals = Vec::new();
    for r in refs {
        let v = parse_ref(r.val_f.as_deref()?)?;
        if v.1 > v.3 || v.2 != v.4 { return None; } // 必须单列
        vals.push(v);
    }
    let v0 = vals[0].clone();
    for (k, v) in vals.iter().enumerate() {
        if v.0 != v0.0 || v.1 != v0.1 || v.3 != v0.3 { return None; }
        if v.2 != v0.2 + k as u32 { return None; }
    }
    let nrows = (v0.3 - v0.1 + 1) as usize;
    // 系列名:全有或全无
    let n_name = refs.iter().filter(|r| r.name_f.is_some()).count();
    let header_row = if n_name == 0 { false } else if n_name == refs.len() { true } else { return None };
    if header_row {
        let hr = v0.1.checked_sub(1)?;
        for (k, r) in refs.iter().enumerate() {
            let n = parse_ref(r.name_f.as_deref()?)?;
            if n.0 != v0.0 || n.1 != hr || n.3 != hr || n.2 != v0.2 + k as u32 || n.4 != n.2 { return None; }
        }
    }
    // 分类列:全有(同一引用)或全无
    let n_cat = refs.iter().filter(|r| r.cat_f.is_some()).count();
    let cat_col = if n_cat == 0 { false } else if n_cat == refs.len() { true } else { return None };
    if cat_col {
        let cc = v0.2.checked_sub(1)?;
        for r in refs {
            let c = parse_ref(r.cat_f.as_deref()?)?;
            if c.0 != v0.0 || c.1 != v0.1 || c.3 != v0.3 || c.2 != cc || c.4 != cc { return None; }
        }
        if m.x_labels.len() != nrows { return None; }
    }
    if m.series.iter().any(|s| s.data.len() != nrows) { return None; }
    let sheet = idx(&v0.0)?;
    Some(roe_model::impress::ChartSource {
        sheet,
        r1: v0.1 - header_row as u32,
        c1: v0.2 - cat_col as u32,
        r2: v0.3,
        c2: v0.2 + refs.len() as u32 - 1,
        header_row,
        cat_col,
        pivot: None,
    })
}

pub(crate) fn parse_ooxml_chart_xml(
    xml: &str,
    theme_colors: &HashMap<String, Color>,
    clr_map: &HashMap<String, String>,
) -> Option<ChartModel> {
    parse_ooxml_chart_xml_with_refs(xml, theme_colors, clr_map).map(|(m, _)| m)
}

pub(crate) fn parse_ooxml_chart_xml_with_refs(
    xml: &str,
    theme_colors: &HashMap<String, Color>,
    clr_map: &HashMap<String, String>,
) -> Option<(ChartModel, Vec<SerRefs>)> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut kind = ChartKind::Bar;
    let mut title = None::<String>;
    let mut x_labels: Vec<String> = Vec::new();
    let mut series: Vec<ChartSeries> = Vec::new();
    let mut ser_refs: Vec<SerRefs> = Vec::new();
    let mut in_f = false;
    let mut f_buf = String::new();
    let mut cur_name_f: Option<String> = None;
    let mut cur_cat_f: Option<String> = None;
    let mut cur_val_f: Option<String> = None;
    let mut cur_ref_bad = false;

    let mut in_title = false;
    let mut in_title_t = false;
    let mut title_buf = String::new();
    let mut in_ser = false;
    let mut in_ser_tx = false;
    let mut in_ser_tx_t = false;
    let mut ser_name_buf = String::new();
    let mut in_cat = false;
    let mut in_cat_pt = false;
    let mut cat_buf = String::new();
    let mut in_val = false;
    let mut in_val_pt = false;
    let mut val_buf = String::new();
    let mut cur_ser_name = String::new();
    let mut cur_x_labels: Vec<String> = Vec::new();
    let mut cur_vals: Vec<f64> = Vec::new();
    let mut cur_xvals: Vec<Option<f64>> = Vec::new();
    let mut cur_sizes: Vec<f64> = Vec::new();
    let mut in_xval = false;
    let mut in_bsize = false;
    let mut in_fmt = false;
    let mut cur_cat_fmt = String::new();
    let mut found_chart = false;
    let mut in_line_chart = false;
    let mut cur_ser_trend = false;
    let mut has_legend = false;
    let mut has_grid = false;
    let mut legend_pos: Option<roe_model::impress::LegendPos> = None;
    let mut x_axis_label = String::new();
    let mut y_axis_label = String::new();
    let mut in_cat_ax = false;
    let mut in_val_ax = false;
    let mut in_ser_sppr = false;
    let mut cur_ser_scheme_color: Option<String> = None;
    let mut cur_ser_rgb: Option<Color> = None;
    let mut in_axis_title = false;
    let mut in_axis_title_t = false;
    let mut cat_ax_title_buf = String::new();
    let mut val_ax_title_buf = String::new();
    let mut gap_width_pct: Option<f32> = None;
    let mut overlap_pct: Option<f32> = None;
    let mut grouping = roe_model::impress::ChartGrouping::Standard;
    let mut hole_size_pct: Option<f32> = None;
    // 扇区描边色：取第一个 <c:dPt><c:spPr><a:ln> 里的第一个颜色
    let mut in_dpt = false;
    let mut in_dpt_ln = false;
    let mut slice_border_color: Option<Color> = None;
    // 数据标签：任一 <c:dLbls> 内出现 showVal=1 即视为显示；位置取第一个 dLblPos
    // 标题占位：有 <c:title> 块但没有文字时，用默认文字
    let mut title_block_seen = false;
    let mut x_axis_title_block = false;
    let mut y_axis_title_block = false;
    let mut auto_title_deleted = false;
    let mut in_dlbls = false;
    let mut data_labels = roe_model::impress::DataLabels::default();
    let mut dlbl_pos_set = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                match e.local_name().as_ref() {
                    b"barChart" | b"bar3DChart" => { if !found_chart { kind = ChartKind::Bar; } found_chart = true; }
                    b"stockChart" => { if !found_chart { kind = ChartKind::Stock; } found_chart = true; }
                    b"lineChart" | b"line3DChart" => { if !found_chart { kind = ChartKind::Line; } found_chart = true; in_line_chart = true; }
                    b"pieChart" | b"pie3DChart" => { if !found_chart { kind = ChartKind::Pie; } found_chart = true; }
                    b"scatterChart" | b"bubbleChart" => { if !found_chart { kind = ChartKind::Scatter; } found_chart = true; }
                    b"radarChart" => { if !found_chart { kind = ChartKind::Radar; } found_chart = true; }
                    b"areaChart" | b"area3DChart" => { if !found_chart { kind = ChartKind::Area; } found_chart = true; }
                    b"doughnutChart" => { if !found_chart { kind = ChartKind::Doughnut; } found_chart = true; }
                    b"legend" => { has_legend = true; }
                    b"majorGridlines" => { has_grid = true; }
                    b"trendline" if in_ser => { cur_ser_trend = true; }
                    b"legendPos" => {
                        legend_pos = match attr_str(e, b"val").as_deref() {
                            Some("t") => Some(roe_model::impress::LegendPos::Top),
                            Some("b") => Some(roe_model::impress::LegendPos::Bottom),
                            Some("l") => Some(roe_model::impress::LegendPos::Left),
                            Some("r") => Some(roe_model::impress::LegendPos::Right),
                            _ => None,
                        };
                    }
                    b"dPt" => { in_dpt = true; }
                    b"dLbls" => { in_dlbls = true; data_labels.explicit = true; }
                    b"ln" if in_dpt => { in_dpt_ln = true; }
                    b"catAx" => { in_cat_ax = true; }
                    b"valAx" => { in_val_ax = true; }
                    b"title" if in_cat_ax || in_val_ax => {
                        in_axis_title = true;
                        if in_cat_ax { x_axis_title_block = true; } else { y_axis_title_block = true; }
                        if in_cat_ax { cat_ax_title_buf.clear(); } else { val_ax_title_buf.clear(); }
                    }
                    b"t" if in_axis_title => { in_axis_title_t = true; }
                    b"title" if !in_ser => { in_title = true; title_block_seen = true; title_buf.clear(); }
                    b"t" if in_title => { in_title_t = true; }
                    b"ser" => {
                        in_ser = true;
                        cur_ser_name.clear();
                        cur_x_labels.clear(); cur_xvals.clear(); cur_sizes.clear(); cur_cat_fmt.clear();
                        cur_vals.clear();
                        cur_ser_scheme_color = None;
                        cur_ser_rgb = None;
                        cur_ser_trend = false;
                    }
                    b"f" if in_ser => { in_f = true; f_buf.clear(); }
                    b"spPr" if in_ser => { in_ser_sppr = true; }
                    b"tx" if in_ser => { in_ser_tx = true; ser_name_buf.clear(); }
                    b"t" if in_ser_tx => { in_ser_tx_t = true; }
                    b"v" if in_ser_tx && !in_cat && !in_val => { in_ser_tx_t = true; }
                    b"cat" | b"xVal" if in_ser => { in_cat = true; in_xval = matches!(e.local_name().as_ref(), b"xVal"); }
                    b"bubbleSize" if in_ser => { in_val = true; in_bsize = true; }
                    b"formatCode" if in_cat => { in_fmt = true; cur_cat_fmt.clear(); }
                    b"pt" if in_cat => { in_cat_pt = true; cat_buf.clear(); }
                    b"v" if in_cat_pt => {}
                    b"val" | b"yVal" if in_ser => { in_val = true; }
                    b"pt" if in_val => { in_val_pt = true; val_buf.clear(); }
                    b"v" if in_val_pt => {}
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                match e.local_name().as_ref() {
                    b"trendlineType" if in_ser => {
                        if attr_str(e, b"val").as_deref() != Some("linear") { cur_ser_trend = false; }
                    }
                    b"barDir" => {
                        if let Some(v) = attr_str(e, b"val") {
                            if v == "bar" { kind = ChartKind::HorizontalBar; }
                        }
                    }
                    b"legend" => { has_legend = true; }
                    b"majorGridlines" => { has_grid = true; }
                    b"legendPos" => {
                        legend_pos = match attr_str(e, b"val").as_deref() {
                            Some("t") => Some(roe_model::impress::LegendPos::Top),
                            Some("b") => Some(roe_model::impress::LegendPos::Bottom),
                            Some("l") => Some(roe_model::impress::LegendPos::Left),
                            Some("r") => Some(roe_model::impress::LegendPos::Right),
                            _ => None,
                        };
                    }
                    b"autoTitleDeleted" => {
                        auto_title_deleted = attr_str(e, b"val").as_deref() == Some("1");
                    }
                    b"gapWidth" => {
                        gap_width_pct = attr_f32(e, b"val");
                    }
                    b"overlap" => {
                        overlap_pct = attr_f32(e, b"val");
                    }
                    b"holeSize" => {
                        hole_size_pct = attr_f32(e, b"val");
                    }
                    b"showVal" if in_dlbls => {
                        if attr_str(e, b"val").as_deref() == Some("1") {
                            data_labels.show_val = true;
                        }
                    }
                    b"dLblPos" if in_dlbls && !dlbl_pos_set => {
                        use roe_model::impress::DataLabelPos as P;
                        let pos = match attr_str(e, b"val").as_deref() {
                            Some("ctr") => Some(P::Center),
                            Some("inEnd") => Some(P::InsideEnd),
                            Some("inBase") => Some(P::InsideBase),
                            Some("outEnd") => Some(P::OutsideEnd),
                            Some("bestFit") => Some(P::BestFit),
                            Some("l") => Some(P::Left),
                            Some("r") => Some(P::Right),
                            Some("t") => Some(P::Top),
                            Some("b") => Some(P::Bottom),
                            _ => None,
                        };
                        if let Some(p) = pos {
                            data_labels.position = p;
                            dlbl_pos_set = true;
                        }
                    }
                    b"grouping" => {
                        // 只取第一个 grouping（复合图表暂不区分）
                        if grouping == roe_model::impress::ChartGrouping::Standard {
                            grouping = match attr_str(e, b"val").as_deref() {
                                Some("stacked") => roe_model::impress::ChartGrouping::Stacked,
                                Some("percentStacked") => roe_model::impress::ChartGrouping::PercentStacked,
                                _ => roe_model::impress::ChartGrouping::Standard,
                            };
                        }
                    }
                    b"schemeClr" if in_dpt_ln && slice_border_color.is_none() => {
                        slice_border_color = attr_str(e, b"val")
                            .as_deref()
                            .and_then(|slot| theme_colors.get(normalize_scheme_color_slot(slot, clr_map)))
                            .copied();
                    }
                    b"srgbClr" if in_dpt_ln && slice_border_color.is_none() => {
                        if let Some(hex) = attr_str(e, b"val") {
                            if hex.len() == 6 {
                                if let (Ok(r), Ok(g), Ok(b)) = (
                                    u8::from_str_radix(&hex[0..2], 16),
                                    u8::from_str_radix(&hex[2..4], 16),
                                    u8::from_str_radix(&hex[4..6], 16),
                                ) {
                                    slice_border_color = Some(Color { r, g, b, a: 255 });
                                }
                            }
                        }
                    }
                    b"srgbClr" if in_ser_sppr && cur_ser_rgb.is_none() => {
                        if let Some(hex) = attr_str(e, b"val") {
                            if hex.len() == 6 {
                                if let (Ok(r), Ok(g), Ok(b)) = (
                                    u8::from_str_radix(&hex[0..2], 16),
                                    u8::from_str_radix(&hex[2..4], 16),
                                    u8::from_str_radix(&hex[4..6], 16),
                                ) {
                                    cur_ser_rgb = Some(Color { r, g, b, a: 255 });
                                }
                            }
                        }
                    }
                    b"schemeClr" if in_ser_sppr && cur_ser_scheme_color.is_none() => {
                        cur_ser_scheme_color = attr_str(e, b"val");
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                match e.local_name().as_ref() {
                    b"ln" if in_dpt_ln => { in_dpt_ln = false; }
                    b"dLbls" if in_dlbls => { in_dlbls = false; }
                    b"dPt" if in_dpt => { in_dpt = false; in_dpt_ln = false; }
                    b"title" if in_axis_title => {
                        in_axis_title = false;
                    }
                    b"t" if in_axis_title_t => { in_axis_title_t = false; }
                    b"catAx" if in_cat_ax => {
                        in_cat_ax = false;
                        let t = cat_ax_title_buf.trim().to_string();
                        if !t.is_empty() { x_axis_label = t; }
                    }
                    b"valAx" if in_val_ax => {
                        in_val_ax = false;
                        let t = val_ax_title_buf.trim().to_string();
                        if !t.is_empty() { y_axis_label = t; }
                    }
                    b"title" if in_title => {
                        in_title = false;
                        let t = title_buf.trim().to_string();
                        if !t.is_empty() { title = Some(t); }
                    }
                    b"t" if in_title_t => { in_title_t = false; }
                    b"tx" if in_ser_tx => {
                        in_ser_tx = false;
                        cur_ser_name = ser_name_buf.trim().to_string();
                    }
                    b"t" if in_ser_tx_t => { in_ser_tx_t = false; }
                    b"v" if in_ser_tx_t && !in_cat_pt && !in_val_pt => { in_ser_tx_t = false; }
                    b"pt" if in_cat_pt => {
                        in_cat_pt = false;
                        let raw_lab = cat_buf.trim().to_string();
                        let lab = if !in_xval && is_date_fmt(&cur_cat_fmt) {
                            raw_lab.parse::<f64>().ok().filter(|v| *v >= 1.0)
                                .map(|v| serial_to_date_text(v.floor() as i64))
                                .unwrap_or(raw_lab)
                        } else { raw_lab };
                        cur_x_labels.push(lab);
                        if in_xval { cur_xvals.push(cat_buf.trim().parse::<f64>().ok()); }
                    }
                    b"f" if in_f => {
                        in_f = false;
                        let t = f_buf.trim().to_string();
                        if in_xval || in_bsize { cur_ref_bad = true; }
                        else if in_ser_tx { cur_name_f = Some(t); }
                        else if in_cat { cur_cat_f = Some(t); }
                        else if in_val { cur_val_f = Some(t); }
                    }
                    b"formatCode" if in_fmt => { in_fmt = false; }
                    b"cat" | b"xVal" if in_cat => { in_cat = false; in_xval = false; }
                    b"pt" if in_val_pt => {
                        in_val_pt = false;
                        let v = val_buf.trim().parse::<f64>().unwrap_or(0.0);
                        if in_bsize { cur_sizes.push(v); } else { cur_vals.push(v); }
                    }
                    b"val" | b"yVal" if in_val => { in_val = false; }
                    b"bubbleSize" if in_val => { in_val = false; in_bsize = false; }
                    b"spPr" if in_ser_sppr => { in_ser_sppr = false; }
                    b"lineChart" | b"line3DChart" => { in_line_chart = false; }
                    b"ser" if in_ser => {
                        in_ser = false;
                        in_ser_tx = false;
                        if x_labels.is_empty() {
                            x_labels = cur_x_labels.drain(..).collect();
                        }
                        ser_refs.push(SerRefs {
                            name_f: cur_name_f.take(),
                            cat_f: cur_cat_f.take(),
                            val_f: cur_val_f.take(),
                            unsupported: std::mem::take(&mut cur_ref_bad),
                        });
                        let resolved_color = cur_ser_scheme_color.as_deref()
                            .and_then(|slot| theme_colors.get(normalize_scheme_color_slot(slot, clr_map)))
                            .copied();
                        series.push(ChartSeries {
                            name: cur_ser_name.clone(),
                            data: cur_vals.drain(..).collect(),
                            color: cur_ser_rgb.take().or(resolved_color),
                            as_line: in_line_chart,
                            trendline: cur_ser_trend,
                            x_values: if !cur_xvals.is_empty() && cur_xvals.iter().all(|x| x.is_some()) {
                                Some(cur_xvals.drain(..).flatten().collect())
                            } else { cur_xvals.clear(); None },
                            sizes: if cur_sizes.is_empty() { None } else { Some(cur_sizes.drain(..).collect()) },
                        });
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(ref e)) => {
                let t = e.unescape().unwrap_or_default();
                if in_title_t { title_buf.push_str(&t); }
                if in_axis_title_t {
                    if in_cat_ax { cat_ax_title_buf.push_str(&t); }
                    else if in_val_ax { val_ax_title_buf.push_str(&t); }
                }
                if in_ser_tx_t { ser_name_buf.push_str(&t); }
                if in_cat_pt { cat_buf.push_str(&t); }
                if in_fmt { cur_cat_fmt.push_str(&t); }
                if in_val_pt { val_buf.push_str(&t); }
                if in_f { f_buf.push_str(&t); }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    if !found_chart { return None; }
    if title.is_none() && title_block_seen && !auto_title_deleted {
        title = Some(roe_model::impress::DEFAULT_CHART_TITLE.to_string());
    }
    if x_axis_label.is_empty() && x_axis_title_block {
        x_axis_label = roe_model::impress::DEFAULT_X_AXIS_TITLE.to_string();
    }
    if y_axis_label.is_empty() && y_axis_title_block {
        y_axis_label = roe_model::impress::DEFAULT_Y_AXIS_TITLE.to_string();
    }
    let model = ChartModel {
        id: 0,
        kind, title, x_labels, series, x_pt: 0.0, y_pt: 0.0, width_pt: 300.0, height_pt: 300.0,
        show_legend: has_legend, show_grid: has_grid,
        x_axis_label, y_axis_label,
        border_color: Color { r: 0xcc, g: 0xcc, b: 0xcc, a: 255 },
        border_width: 1.0,
        gap_width_pct,
        overlap_pct,
        grouping,
        hole_size_pct,
        slice_border_color,
        data_labels,
        legend_pos,
        source: pivot_source_from_xml(xml),
    };
    Some((model, ser_refs))
}

/// 解析 `[文件名]工作表名!透视表名`,返回工作表名。
/// 方括号内文件名忽略;工作表名带单引号时去引号并还原 `''`;再还原 XML 转义。
fn parse_pivot_ref_sheet(text: &str) -> Option<String> {
    let mut t = text.trim();
    if t.starts_with('[') {
        let e = t.find(']')?;
        t = &t[e + 1..];
    }
    let bang = t.rfind('!')?;
    let mut sheet = t[..bang].trim().to_string();
    if sheet.len() >= 2 && sheet.starts_with('\'') && sheet.ends_with('\'') {
        sheet = sheet[1..sheet.len() - 1].replace("''", "'");
    }
    let sheet = sheet
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    if sheet.is_empty() { None } else { Some(sheet) }
}

/// 在图表 XML 中找 `pivotSource/name` 的文本并解析出透视结果表所在工作表名。
fn extract_pivot_source_sheet(xml: &str) -> Option<String> {
    const TAG: &str = "pivotSource>";
    let mut from = 0usize;
    let start = loop {
        let i = xml[from..].find(TAG)? + from;
        let lt = xml[..i].rfind('<')?;
        let between = &xml[lt + 1..i];
        if !between.starts_with('/') && !between.contains('>') {
            break i + TAG.len();
        }
        from = i + 1;
    };
    let end = xml[start..].find(TAG)? + start;
    let inner = &xml[start..end];
    let ni = inner.find("name>")?;
    let rest = &inner[ni + "name>".len()..];
    let te = rest.find('<')?;
    parse_pivot_ref_sheet(&rest[..te])
}

/// 透视图:由 pivotSource 生成 ChartSource(pivot=Some(工作表名),区域字段为占位值,不参与取数)。
fn pivot_source_from_xml(xml: &str) -> Option<roe_model::impress::ChartSource> {
    let sheet_name = extract_pivot_source_sheet(xml)?;
    Some(roe_model::impress::ChartSource {
        sheet: 0,
        r1: 0,
        c1: 0,
        r2: 0,
        c2: 0,
        header_row: false,
        cat_col: true,
        pivot: Some(sheet_name),
    })
}

#[cfg(test)]
mod pivot_source_tests {
    use super::*;

    #[test]
    fn ref_with_workbook_prefix() {
        assert_eq!(parse_pivot_ref_sheet("[pivot_test.xlsx]Sheet1!PivotTable1"), Some("Sheet1".into()));
    }

    #[test]
    fn ref_without_prefix() {
        assert_eq!(parse_pivot_ref_sheet("Sheet1!PivotTable1"), Some("Sheet1".into()));
    }

    #[test]
    fn ref_quoted_sheet_with_space_and_apostrophe() {
        assert_eq!(parse_pivot_ref_sheet("[a.xlsx]'数据 透视'!PT"), Some("数据 透视".into()));
        assert_eq!(parse_pivot_ref_sheet("[a.xlsx]'Bob''s'!PT"), Some("Bob's".into()));
    }

    #[test]
    fn ref_invalid() {
        assert_eq!(parse_pivot_ref_sheet(""), None);
        assert_eq!(parse_pivot_ref_sheet("NoBang"), None);
        assert_eq!(parse_pivot_ref_sheet("[a.xlsx]!PT"), None);
    }

    #[test]
    fn extract_ignores_closing_tag_and_prefix() {
        let x = "<c:chartSpace><c:pivotSource><c:name>[f.xlsx]S1!P</c:name><c:fmtId val=\"0\"/></c:pivotSource></c:chartSpace>";
        assert_eq!(extract_pivot_source_sheet(x), Some("S1".into()));
        assert_eq!(extract_pivot_source_sheet("<c:chartSpace></c:chartSpace>"), None);
        let nop = "<chartSpace><pivotSource><name>S2!P</name></pivotSource></chartSpace>";
        assert_eq!(extract_pivot_source_sheet(nop), Some("S2".into()));
    }

    #[test]
    fn whole_chart_gets_pivot_source() {
        let xml = r#"<c:chartSpace xmlns:c="c"><c:pivotSource><c:name>[a.xlsx]Sheet1!PT</c:name><c:fmtId val="0"/></c:pivotSource><c:chart><c:plotArea><c:barChart><c:ser><c:idx val="0"/><c:val><c:numRef><c:f>S!$B$2</c:f><c:numCache><c:ptCount val="1"/><c:pt idx="0"><c:v>1</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
        let m = parse_ooxml_chart_xml(xml, &HashMap::new(), &HashMap::new()).expect("chart");
        let src = m.source.expect("source");
        assert_eq!(src.pivot, Some("Sheet1".to_string()));
        let plain = xml.replace("<c:pivotSource><c:name>[a.xlsx]Sheet1!PT</c:name><c:fmtId val=\"0\"/></c:pivotSource>", "");
        let m2 = parse_ooxml_chart_xml(&plain, &HashMap::new(), &HashMap::new()).expect("chart");
        assert!(m2.source.is_none());
    }
}

#[cfg(test)]
mod bubble_x_tests {
    use super::*;
    use std::collections::HashMap;

    fn parse(xml: &str) -> ChartModel {
        parse_ooxml_chart_xml(xml, &HashMap::new(), &HashMap::new()).expect("chart")
    }

    #[test]
    fn bubble_reads_x_values_and_sizes_as_scatter() {
        let xml = r#"<c:chartSpace xmlns:c="c"><c:chart><c:plotArea><c:bubbleChart><c:ser><c:idx val="0"/><c:order val="0"/><c:tx><c:strRef><c:f>S!$B$1</c:f><c:strCache><c:ptCount val="1"/><c:pt idx="0"><c:v>Y</c:v></c:pt></c:strCache></c:strRef></c:tx><c:xVal><c:numRef><c:f>S!$A$2:$A$4</c:f><c:numCache><c:ptCount val="3"/><c:pt idx="0"><c:v>0.7</c:v></c:pt><c:pt idx="1"><c:v>1.8</c:v></c:pt><c:pt idx="2"><c:v>2.6</c:v></c:pt></c:numCache></c:numRef></c:xVal><c:yVal><c:numRef><c:f>S!$B$2:$B$4</c:f><c:numCache><c:ptCount val="3"/><c:pt idx="0"><c:v>2.7</c:v></c:pt><c:pt idx="1"><c:v>3.2</c:v></c:pt><c:pt idx="2"><c:v>0.8</c:v></c:pt></c:numCache></c:numRef></c:yVal><c:bubbleSize><c:numRef><c:f>S!$C$2:$C$4</c:f><c:numCache><c:ptCount val="3"/><c:pt idx="0"><c:v>10</c:v></c:pt><c:pt idx="1"><c:v>4</c:v></c:pt><c:pt idx="2"><c:v>8</c:v></c:pt></c:numCache></c:numRef></c:bubbleSize></c:ser></c:bubbleChart></c:plotArea></c:chart></c:chartSpace>"#;
        let m = parse(xml);
        assert!(matches!(m.kind, ChartKind::Scatter));
        assert_eq!(m.series.len(), 1);
        assert_eq!(m.series[0].data, vec![2.7, 3.2, 0.8]);
        assert_eq!(m.series[0].x_values, Some(vec![0.7, 1.8, 2.6]));
        assert_eq!(m.series[0].sizes, Some(vec![10.0, 4.0, 8.0]));
    }

    #[test]
    fn legend_pos_is_parsed() {
        use roe_model::impress::LegendPos;
        let mk = |inner: &str| format!(r#"<c:chartSpace xmlns:c="c"><c:chart><c:plotArea><c:barChart><c:ser><c:idx val="0"/><c:val><c:numRef><c:f>S!$B$2</c:f><c:numCache><c:ptCount val="1"/><c:pt idx="0"><c:v>1</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser></c:barChart></c:plotArea>{inner}</c:chart></c:chartSpace>"#);
        for (v, want) in [("l", LegendPos::Left), ("r", LegendPos::Right), ("t", LegendPos::Top), ("b", LegendPos::Bottom)] {
            let m = parse(&mk(&format!(r#"<c:legend><c:legendPos val="{v}"/></c:legend>"#)));
            assert!(m.show_legend);
            assert_eq!(m.legend_pos, Some(want), "val={v}");
        }
        let m = parse(&mk(r#"<c:legend><c:legendPos val="tr"/></c:legend>"#));
        assert_eq!(m.legend_pos, None);
        let m = parse(&mk(""));
        assert!(!m.show_legend && m.legend_pos.is_none());
    }

    #[test]
    fn scatter_with_text_x_keeps_old_behavior() {
        let xml = r#"<c:chartSpace xmlns:c="c"><c:chart><c:plotArea><c:scatterChart><c:ser><c:idx val="0"/><c:xVal><c:strRef><c:f>S!$A$2:$A$3</c:f><c:strCache><c:ptCount val="2"/><c:pt idx="0"><c:v>a</c:v></c:pt><c:pt idx="1"><c:v>b</c:v></c:pt></c:strCache></c:strRef></c:xVal><c:yVal><c:numRef><c:f>S!$B$2:$B$3</c:f><c:numCache><c:ptCount val="2"/><c:pt idx="0"><c:v>1</c:v></c:pt><c:pt idx="1"><c:v>2</c:v></c:pt></c:numCache></c:numRef></c:yVal></c:ser></c:scatterChart></c:plotArea></c:chart></c:chartSpace>"#;
        let m = parse(xml);
        assert_eq!(m.series[0].data, vec![1.0, 2.0]);
        assert_eq!(m.series[0].x_values, None);
        assert_eq!(m.series[0].sizes, None);
    }
}


/// 数字格式串是否为日期格式(yyyy/m/d、m/d/yyyy 等);General 不算。
fn is_date_fmt(f: &str) -> bool {
    let l = f.to_ascii_lowercase();
    l.contains("yy") || l.contains("dd") || l.contains("m/d") || l.contains("d/m")
}

/// Excel 序列号(1900 日期系统,起点 1899-12-30)转 "yyyy/m/d"。
fn serial_to_date_text(n: i64) -> String {
    let z = n - 25569 + 719468; // 距 1970-01-01 的天数,再平移到 0000-03-01
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{}/{}/{}", y, m, d)
}

#[cfg(test)]
mod stock_tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn serial_to_date() {
        assert_eq!(serial_to_date_text(37261), "2002/1/5");
        assert_eq!(serial_to_date_text(37265), "2002/1/9");
        assert_eq!(serial_to_date_text(25569), "1970/1/1");
        assert_eq!(serial_to_date_text(61), "1900/3/1");
    }

    #[test]
    fn date_fmt_detection() {
        assert!(is_date_fmt("yyyy/m/d"));
        assert!(is_date_fmt("m/d/yyyy"));
        assert!(!is_date_fmt("General"));
        assert!(!is_date_fmt("0.00"));
    }

    #[test]
    fn stock_chart_four_series_with_date_labels() {
        let mut sers = String::new();
        for k in 0..4 {
            sers.push_str(&format!(
                r#"<c:ser><c:idx val="{k}"/><c:tx><c:strRef><c:f>S!$B$1</c:f><c:strCache><c:ptCount val="1"/><c:pt idx="0"><c:v>s{k}</c:v></c:pt></c:strCache></c:strRef></c:tx><c:cat><c:numRef><c:f>S!$A$2:$A$3</c:f><c:numCache><c:formatCode>yyyy/m/d</c:formatCode><c:ptCount val="2"/><c:pt idx="0"><c:v>37261</c:v></c:pt><c:pt idx="1"><c:v>37262</c:v></c:pt></c:numCache></c:numRef></c:cat><c:val><c:numRef><c:f>S!$B$2:$B$3</c:f><c:numCache><c:formatCode>General</c:formatCode><c:ptCount val="2"/><c:pt idx="0"><c:v>{a}</c:v></c:pt><c:pt idx="1"><c:v>{b}</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser>"#,
                k = k, a = 10 + k, b = 20 + k
            ));
        }
        let xml = format!(r#"<c:chartSpace xmlns:c="c"><c:chart><c:plotArea><c:stockChart>{}<c:hiLowLines/></c:stockChart></c:plotArea></c:chart></c:chartSpace>"#, sers);
        let m = parse_ooxml_chart_xml(&xml, &HashMap::new(), &HashMap::new()).expect("chart");
        assert!(matches!(m.kind, ChartKind::Stock));
        assert_eq!(m.series.len(), 4);
        assert_eq!(m.x_labels, vec!["2002/1/5".to_string(), "2002/1/6".to_string()]);
        assert_eq!(m.series[3].data, vec![13.0, 23.0]);
    }
}


#[cfg(test)]
mod ref_parse_tests {
    use super::*;
    use roe_model::impress::ChartSource;

    fn model(src: Option<serde_json::Value>) -> ChartModel {
        let mut v = serde_json::json!({
            "kind": "Bar", "title": "T", "x_labels": ["a", "b"],
            "series": [{"name": "S1", "data": [1.0, 2.0]}, {"name": "S2", "data": [3.0, 4.0]}],
            "show_legend": true
        });
        if let Some(s) = src { v["source"] = s; }
        serde_json::from_value(v).unwrap()
    }
    fn parse_back(xml: &str) -> (ChartModel, Vec<SerRefs>) {
        parse_ooxml_chart_xml_with_refs(xml, &HashMap::new(), &HashMap::new()).expect("parse")
    }

    #[test]
    fn parse_ref_cases() {
        assert_eq!(parse_ref("'My''s'!$B$1"), Some(("My's".into(), 0, 1, 0, 1)));
        assert_eq!(parse_ref("S!$A$2:$A$4"), Some(("S".into(), 1, 0, 3, 0)));
        assert_eq!(parse_ref("S!$AA$10"), Some(("S".into(), 9, 26, 9, 26)));
        assert_eq!(parse_ref("no_bang"), None);
    }

    #[test]
    fn write_then_read_restores_source() {
        let src = serde_json::json!({"sheet": 1, "r1": 0, "c1": 0, "r2": 2, "c2": 2,
            "header_row": true, "cat_col": true});
        let m = model(Some(src));
        let xml = crate::ooxml::chart_writer::chart_to_xml_xlsx(&m, &["x", "My's"]);
        let (back, refs) = parse_back(&xml);
        let names = ["x", "My's"];
        let idx = |n: &str| names.iter().position(|s| s.eq_ignore_ascii_case(n)).map(|i| i as u32);
        let got = source_from_refs(&back, &refs, &idx);
        assert_eq!(got, Some(ChartSource { sheet: 1, r1: 0, c1: 0, r2: 2, c2: 2, header_row: true, cat_col: true, pivot: None }));
    }

    #[test]
    fn write_then_read_no_header_no_cat() {
        let src = serde_json::json!({"sheet": 0, "r1": 3, "c1": 1, "r2": 4, "c2": 2,
            "header_row": false, "cat_col": false});
        let m = model(Some(src));
        let xml = crate::ooxml::chart_writer::chart_to_xml_xlsx(&m, &["d"]);
        let (back, refs) = parse_back(&xml);
        let idx = |n: &str| if n == "d" { Some(0) } else { None };
        let got = source_from_refs(&back, &refs, &idx);
        assert_eq!(got, Some(ChartSource { sheet: 0, r1: 3, c1: 1, r2: 4, c2: 2, header_row: false, cat_col: false, pivot: None }));
    }

    #[test]
    fn literal_chart_has_no_source() {
        let m = model(None);
        let xml = crate::ooxml::chart_writer::chart_to_xml_literal(&m);
        let (back, refs) = parse_back(&xml);
        assert!(source_from_refs(&back, &refs, &|_| Some(0)).is_none());
    }

    #[test]
    fn unknown_sheet_or_gap_columns_not_bound() {
        let src = serde_json::json!({"sheet": 0, "r1": 0, "c1": 0, "r2": 2, "c2": 2,
            "header_row": true, "cat_col": true});
        let xml = crate::ooxml::chart_writer::chart_to_xml_xlsx(&model(Some(src)), &["d"]);
        let (back, mut refs) = parse_back(&xml);
        assert!(source_from_refs(&back, &refs, &|_| None).is_none());
        refs[1].val_f = Some("'d'!$E$2:$E$3".into()); // 列不连续
        assert!(source_from_refs(&back, &refs, &|_| Some(0)).is_none());
    }
}
