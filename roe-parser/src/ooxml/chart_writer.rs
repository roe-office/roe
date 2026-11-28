//! v222: ChartModel -> DrawingML 图表部件（chartN.xml）与幻灯片里的图表框
//! 不嵌入工作簿，只写缓存（numCache/strCache），PowerPoint/WPS 可显示。
use roe_model::common::Color;
use roe_model::impress::{ChartGrouping, ChartKind, ChartModel, ChartSeries, Shape};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
fn hex(c: &Color) -> String {
    format!("{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}
fn col(i: usize) -> char {
    (b'B' + (i.min(24) as u8)) as char
}

/// 图表数据引用方式。
/// Sheet1:写 <c:f>Sheet1!...(历史行为,pptx/docx 沿用);
/// Literal:写 strLit/numLit 字面量,不带 <c:f>(xlsx 用,避免引用到错误的 sheet)。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Refs<'a> {
    Sheet1,
    Literal,
    /// xlsx:绑定到真实单元格区域,写 <c:f>
    Bound(&'a Bind),
}

/// 绑定上下文:sheet 名 + 0-based 区域 + 首行表头/首列分类。
#[derive(PartialEq, Eq)]
struct Bind {
    sheet: String,
    r1: u32,
    c1: u32,
    r2: u32,
    c2: u32,
    header_row: bool,
    cat_col: bool,
}

fn col_name(c: u32) -> String {
    let mut n = c + 1;
    let mut v: Vec<char> = Vec::new();
    while n > 0 {
        n -= 1;
        v.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    v.iter().rev().collect()
}

impl Bind {
    fn q(&self) -> String {
        esc(&format!("'{}'", self.sheet.replace('\'', "''")))
    }
    fn first_data_col(&self) -> u32 { self.c1 + self.cat_col as u32 }
    fn data_r1(&self) -> u32 { self.r1 + self.header_row as u32 }
    fn ser_name_f(&self, i: usize) -> String {
        format!("{}!${}${}", self.q(), col_name(self.first_data_col() + i as u32), self.r1 + 1)
    }
    fn cat_f(&self) -> String {
        let c = col_name(self.c1);
        format!("{}!${c}${}:${c}${}", self.q(), self.data_r1() + 1, self.r2 + 1)
    }
    fn val_f(&self, i: usize) -> String {
        let c = col_name(self.first_data_col() + i as u32);
        format!("{}!${c}${}:${c}${}", self.q(), self.data_r1() + 1, self.r2 + 1)
    }
}

pub fn content_type_overrides(n: usize) -> String {
    let mut s = String::new();
    for i in 1..=n {
        s.push_str(&format!(
            "<Override PartName=\"/ppt/charts/chart{i}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawingml.chart+xml\"/>"
        ));
    }
    s.push_str("</Types>");
    s
}

pub fn graphic_frame_xml(shape: &Shape, rid: &str) -> String {
    let x = (shape.position.x() * 12700.0).round() as i64;
    let y = (shape.position.y() * 12700.0).round() as i64;
    let w = (shape.position.w() * 12700.0).round() as i64;
    let h = (shape.position.h() * 12700.0).round() as i64;
    format!(
        "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"{id}\" name=\"Chart {id}\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>\
<p:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{w}\" cy=\"{h}\"/></p:xfrm>\
<a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/chart\">\
<c:chart xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" r:id=\"{rid}\"/>\
</a:graphicData></a:graphic></p:graphicFrame>\n",
        id = shape.id
    )
}

fn labels(m: &ChartModel) -> Vec<String> {
    let n = m.series.iter().map(|s| s.data.len()).max().unwrap_or(0).max(m.x_labels.len());
    (0..n)
        .map(|i| m.x_labels.get(i).cloned().unwrap_or_else(|| (i + 1).to_string()))
        .collect()
}

fn tx_xml(i: usize, s: &ChartSeries, r: Refs) -> String {
    if let Refs::Bound(b) = r {
        if b.header_row {
            return format!(
                "<c:tx><c:strRef><c:f>{f}</c:f><c:strCache><c:ptCount val=\"1\"/><c:pt idx=\"0\"><c:v>{n}</c:v></c:pt></c:strCache></c:strRef></c:tx>",
                f = b.ser_name_f(i),
                n = esc(&s.name)
            );
        }
    }
    if r != Refs::Sheet1 {
        return format!("<c:tx><c:v>{}</c:v></c:tx>", esc(&s.name));
    }
    format!(
        "<c:tx><c:strRef><c:f>Sheet1!${c}$1</c:f><c:strCache><c:ptCount val=\"1\"/><c:pt idx=\"0\"><c:v>{n}</c:v></c:pt></c:strCache></c:strRef></c:tx>",
        c = col(i),
        n = esc(&s.name)
    )
}

fn cat_xml(labs: &[String], r: Refs) -> String {
    let n = labs.len();
    let mut pts = String::new();
    for (i, l) in labs.iter().enumerate() {
        pts.push_str(&format!("<c:pt idx=\"{i}\"><c:v>{}</c:v></c:pt>", esc(l)));
    }
    if let Refs::Bound(b) = r {
        if b.cat_col {
            return format!(
                "<c:cat><c:strRef><c:f>{}</c:f><c:strCache><c:ptCount val=\"{n}\"/>{pts}</c:strCache></c:strRef></c:cat>",
                b.cat_f()
            );
        }
    }
    if r != Refs::Sheet1 {
        return format!("<c:cat><c:strLit><c:ptCount val=\"{n}\"/>{pts}</c:strLit></c:cat>");
    }
    format!(
        "<c:cat><c:strRef><c:f>Sheet1!$A$2:$A${last}</c:f><c:strCache><c:ptCount val=\"{n}\"/>{pts}</c:strCache></c:strRef></c:cat>",
        last = n + 1
    )
}

fn num_xml(tag: &str, f: Option<&str>, vals: &[f64]) -> String {
    let n = vals.len();
    let mut pts = String::new();
    for (i, v) in vals.iter().enumerate() {
        let v = if v.is_finite() { *v } else { 0.0 };
        pts.push_str(&format!("<c:pt idx=\"{i}\"><c:v>{v}</c:v></c:pt>"));
    }
    let Some(f) = f else {
        return format!(
            "<c:{tag}><c:numLit><c:formatCode>General</c:formatCode><c:ptCount val=\"{n}\"/>{pts}</c:numLit></c:{tag}>"
        );
    };
    format!(
        "<c:{tag}><c:numRef><c:f>{f}</c:f><c:numCache><c:formatCode>General</c:formatCode><c:ptCount val=\"{n}\"/>{pts}</c:numCache></c:numRef></c:{tag}>"
    )
}

fn val_f(i: usize, n: usize, r: Refs) -> Option<String> {
    if let Refs::Bound(b) = r {
        return Some(b.val_f(i));
    }
    if r == Refs::Literal {
        return None;
    }
    Some(format!("Sheet1!${c}$2:${c}${last}", c = col(i), last = n + 1))
}

fn fill_sppr(c: &Option<Color>, line: bool) -> String {
    match c {
        None => String::new(),
        Some(c) => {
            if line {
                format!("<c:spPr><a:ln w=\"28575\" cap=\"rnd\"><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill><a:round/></a:ln></c:spPr>", hex(c))
            } else {
                format!("<c:spPr><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill></c:spPr>", hex(c))
            }
        }
    }
}

/// v318h: 系列没有显式颜色时的默认配色（Office 经典色），
/// 避免 LibreOffice 对无 spPr 的系列不画填充。
fn default_series_color(idx: usize) -> Color {
    const P: [(u8, u8, u8); 6] = [
        (0x5B, 0x9B, 0xD5),
        (0xED, 0x7D, 0x31),
        (0xA5, 0xA5, 0xA5),
        (0xFF, 0xC0, 0x00),
        (0x44, 0x72, 0xC4),
        (0x70, 0xAD, 0x47),
    ];
    let (r, g, b) = P[idx % P.len()];
    Color { r, g, b, a: 255 }
}

fn ser_xml(tag: &str, idx: usize, s: &ChartSeries, labs: &[String], r: Refs) -> String {
    let mut x = format!("<c:ser><c:idx val=\"{idx}\"/><c:order val=\"{idx}\"/>{}", tx_xml(idx, s, r));
    let eff: Option<Color> = s.color.clone().or_else(|| {
        if matches!(tag, "bar" | "line" | "radar" | "scatter" | "area") {
            Some(default_series_color(idx))
        } else {
            None
        }
    });
    let n = s.data.len();
    match tag {
        "scatter" => {
            x.push_str("<c:spPr><a:ln w=\"19050\"><a:noFill/></a:ln></c:spPr>");
            x.push_str(&format!(
                "<c:marker><c:symbol val=\"circle\"/><c:size val=\"7\"/>{}</c:marker>",
                fill_sppr(&eff, false)
            ));
            let xs: Vec<f64> = (0..n)
                .map(|i| labs.get(i).and_then(|l| l.trim().parse::<f64>().ok()).unwrap_or((i + 1) as f64))
                .collect();
            let xf = (r == Refs::Sheet1).then(|| format!("Sheet1!$A$2:$A${}", n + 1));
            x.push_str(&num_xml("xVal", xf.as_deref(), &xs));
            x.push_str(&num_xml("yVal", val_f(idx, n, r).as_deref(), &s.data));
            x.push_str("<c:smooth val=\"0\"/>");
        }
        _ => {
            x.push_str(&fill_sppr(&eff, tag == "line" || tag == "radar"));
            // v318h: 饼图、圆环图按扇区写 c:dPt（顺序必须在 c:cat 之前）
            if tag == "pie" {
                for i in 0..n {
                    let c = default_series_color(i);
                    x.push_str(&format!(
                        "<c:dPt><c:idx val=\"{i}\"/><c:bubble3D val=\"0\"/><c:spPr><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill></c:spPr></c:dPt>",
                        hex(&c)
                    ));
                }
            }
            if tag == "bar" {
                x.push_str("<c:invertIfNegative val=\"0\"/>");
            }
            if tag == "line" {
                x.push_str("<c:marker><c:symbol val=\"circle\"/><c:size val=\"5\"/></c:marker>");
            }
            x.push_str(&cat_xml(labs, r));
            x.push_str(&num_xml("val", val_f(idx, n, r).as_deref(), &s.data));
            if tag == "line" {
                x.push_str("<c:smooth val=\"0\"/>");
            }
        }
    }
    x.push_str("</c:ser>");
    x
}

fn sers(tag: &str, items: &[(usize, &ChartSeries)], labs: &[String], r: Refs) -> String {
    items.iter().map(|(i, s)| ser_xml(tag, *i, s, labs, r)).collect::<String>()
}

fn axis_title(t: &str) -> String {
    if t.trim().is_empty() {
        return String::new();
    }
    format!(
        "<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>{}</a:t></a:r></a:p></c:rich></c:tx><c:overlay val=\"0\"/></c:title>",
        esc(t)
    )
}

const AX1: &str = "500000001";
const AX2: &str = "500000002";

fn cat_ax(pos: &str, title: &str) -> String {
    format!(
        "<c:catAx><c:axId val=\"{AX1}\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/><c:axPos val=\"{pos}\"/>{t}<c:majorTickMark val=\"out\"/><c:minorTickMark val=\"none\"/><c:tickLblPos val=\"nextTo\"/><c:crossAx val=\"{AX2}\"/><c:crosses val=\"autoZero\"/><c:auto val=\"1\"/><c:lblAlgn val=\"ctr\"/><c:lblOffset val=\"100\"/><c:noMultiLvlLbl val=\"0\"/></c:catAx>",
        t = axis_title(title)
    )
}

fn val_ax(id: &str, cross: &str, pos: &str, title: &str, grid: bool, pct: bool) -> String {
    format!(
        "<c:valAx><c:axId val=\"{id}\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/><c:axPos val=\"{pos}\"/>{g}{t}{nf}<c:majorTickMark val=\"out\"/><c:minorTickMark val=\"none\"/><c:tickLblPos val=\"nextTo\"/><c:crossAx val=\"{cross}\"/><c:crosses val=\"autoZero\"/><c:crossBetween val=\"between\"/></c:valAx>",
        g = if grid { "<c:majorGridlines/>" } else { "" },
        t = axis_title(title),
        nf = if pct { "<c:numFmt formatCode=\"0%\" sourceLinked=\"0\"/>" } else { "" }
    )
}

/// pptx/docx 使用:数据引用写 Sheet1!(只写缓存,无工作簿可引用,历史行为)。
pub fn chart_to_xml(m: &ChartModel) -> String {
    chart_to_xml_impl(m, Refs::Sheet1, None)
}

/// xlsx 使用:数据写成 strLit/numLit 字面量,不写 <c:f>。
/// TODO(技术债):
/// 1. xlsx 里的图表目前不绑定单元格,改单元格后图表不会联动(数据本来就是
///    insert_chart 传入的字面量)。二期方案:给 ChartModel 增加真实数据范围
///    (sheet + 区域),写 <c:f> 时用真实引用(sheet 名需用单引号包裹并转义 ')。
/// 2. WPS / OnlyOffice 对 numLit/strLit 与 <c:tx><c:v> 的兼容性尚未真机验证,
///    若显示异常再回头评估。
pub fn chart_to_xml_literal(m: &ChartModel) -> String {
    chart_to_xml_impl(m, Refs::Literal, None)
}

/// 由 source 推出绑定上下文;任何不整齐/不匹配的情况返回 None(退回字面量)。
fn bind_for(m: &ChartModel, sheet_names: &[&str]) -> Option<Bind> {
    let src = m.source.as_ref()?;
    if !matches!(m.kind, ChartKind::Bar | ChartKind::HorizontalBar | ChartKind::Line
        | ChartKind::Area | ChartKind::Radar | ChartKind::Pie | ChartKind::Doughnut) {
        return None;
    }
    let name = sheet_names.get(src.sheet as usize)?;
    if src.r2 < src.r1 || src.c2 < src.c1 { return None; }
    let ncols = (src.c2 - src.c1 + 1) as usize;
    let nrows = (src.r2 - src.r1 + 1) as usize;
    let data_cols = ncols.checked_sub(src.cat_col as usize)?;
    let data_rows = nrows.checked_sub(src.header_row as usize)?;
    if data_cols == 0 || data_rows == 0 { return None; }
    if m.series.len() != data_cols { return None; }
    if m.series.iter().any(|s| s.data.len() != data_rows) { return None; }
    if src.cat_col && m.x_labels.len() != data_rows { return None; }
    Some(Bind {
        sheet: name.to_string(),
        r1: src.r1, c1: src.c1, r2: src.r2, c2: src.c2,
        header_row: src.header_row, cat_col: src.cat_col,
    })
}

/// xlsx 使用:有有效 source 时写真实 <c:f>(随单元格联动),否则同 chart_to_xml_literal。
pub fn chart_to_xml_xlsx(m: &ChartModel, sheet_names: &[&str]) -> String {
    chart_to_xml_xlsx_pivot(m, sheet_names, None)
}

/// xlsx 使用:同 chart_to_xml_xlsx;pivot_ref 为 Some("[文件名]工作表!透视表名")(WPS 要求方括号文件名且无整体引号,并写 c14:pivotOptions 以显示字段按钮) 时在 <c:chart> 前写 <c:pivotSource>,
/// 让图保持与透视表的关联(调用方须保证该透视表确实写出)。
pub fn chart_to_xml_xlsx_pivot(m: &ChartModel, sheet_names: &[&str], pivot_ref: Option<&str>) -> String {
    match bind_for(m, sheet_names) {
        Some(b) => chart_to_xml_impl(m, Refs::Bound(&b), pivot_ref),
        None => chart_to_xml_impl(m, Refs::Literal, pivot_ref),
    }
}

#[cfg(test)]
mod bound_ref_tests {
    use super::*;

    fn model(src: serde_json::Value, nser: usize) -> ChartModel {
        let sers: Vec<_> = (0..nser)
            .map(|k| serde_json::json!({"name": format!("S{}", k + 1), "data": [1.0, 2.0]}))
            .collect();
        serde_json::from_value(serde_json::json!({
            "kind": "Bar", "title": "T", "x_labels": ["a", "b"],
            "series": sers, "show_legend": true, "source": src
        })).unwrap()
    }
    fn src(header: bool, cat: bool, c2: u32, r2: u32) -> serde_json::Value {
        serde_json::json!({"sheet": 1, "r1": 0, "c1": 0, "r2": r2, "c2": c2,
            "header_row": header, "cat_col": cat})
    }

    #[test]
    fn writes_real_refs_with_quoted_sheet() {
        let m = model(src(true, true, 2, 2), 2);
        let xml = chart_to_xml_xlsx(&m, &["x", "My's"]);
        assert!(xml.contains("<c:f>'My''s'!$B$1</c:f>"), "{xml}");
        assert!(xml.contains("<c:f>'My''s'!$A$2:$A$3</c:f>"), "{xml}");
        assert!(xml.contains("<c:f>'My''s'!$C$2:$C$3</c:f>"), "{xml}");
        assert!(!xml.contains("Sheet1!"), "{xml}");
    }

    #[test]
    fn no_header_no_cat_keeps_literals_for_those_parts() {
        // 区域 A1:B2,无表头无分类 -> 两个系列,各 2 行
        let m = model(src(false, false, 1, 1), 2);
        let xml = chart_to_xml_xlsx(&m, &["x", "d"]);
        assert!(xml.contains("<c:f>'d'!$A$1:$A$2</c:f>"), "{xml}");
        assert!(xml.contains("<c:f>'d'!$B$1:$B$2</c:f>"), "{xml}");
        assert!(xml.contains("<c:strLit>"), "{xml}");
        assert!(xml.contains("<c:tx><c:v>S1</c:v></c:tx>"), "{xml}");
    }

    #[test]
    fn mismatch_falls_back_to_literal() {
        // 区域有 2 个数据列,但模型只有 1 个系列
        let m = model(src(true, true, 2, 2), 1);
        assert!(!chart_to_xml_xlsx(&m, &["x", "y"]).contains("<c:f>"));
        // sheet 下标越界
        let m = model(src(true, true, 2, 2), 2);
        assert!(!chart_to_xml_xlsx(&m, &["x"]).contains("<c:f>"));
    }

    #[test]
    fn col_names() {
        assert_eq!(col_name(0), "A");
        assert_eq!(col_name(25), "Z");
        assert_eq!(col_name(26), "AA");
        assert_eq!(col_name(701), "ZZ");
        assert_eq!(col_name(702), "AAA");
    }
}

fn chart_to_xml_impl(m: &ChartModel, r: Refs, pivot_ref: Option<&str>) -> String {
    let labs = labels(m);
    let all: Vec<(usize, &ChartSeries)> = m.series.iter().enumerate().collect();
    let dl = if m.data_labels.show_val {
        "<c:dLbls><c:showLegendKey val=\"0\"/><c:showVal val=\"1\"/><c:showCatName val=\"0\"/><c:showSerName val=\"0\"/><c:showPercent val=\"0\"/><c:showBubbleSize val=\"0\"/></c:dLbls>"
    } else {
        ""
    };
    let ids = format!("<c:axId val=\"{AX1}\"/><c:axId val=\"{AX2}\"/>");
    let pct = m.grouping == ChartGrouping::PercentStacked;
    let stacked = m.grouping != ChartGrouping::Standard;
    let g_bar = match m.grouping {
        ChartGrouping::Standard => "clustered",
        ChartGrouping::Stacked => "stacked",
        ChartGrouping::PercentStacked => "percentStacked",
    };
    let g_line = match m.grouping {
        ChartGrouping::Standard => "standard",
        ChartGrouping::Stacked => "stacked",
        ChartGrouping::PercentStacked => "percentStacked",
    };

    let mut plot = String::from("<c:layout/>");
    let mut axes = String::new();
    let (xl, yl) = (m.x_axis_label.as_str(), m.y_axis_label.as_str());

    match &m.kind {
        ChartKind::Bar | ChartKind::HorizontalBar => {
            let hbar = matches!(m.kind, ChartKind::HorizontalBar);
            let (lines, bars): (Vec<_>, Vec<_>) = if hbar {
                (Vec::new(), all.clone())
            } else {
                all.iter().copied().partition(|&(_, s)| s.as_line)
            };
            let gap = m.gap_width_pct.unwrap_or(roe_model::impress::DEFAULT_GAP_WIDTH_PCT).round() as i32;
            let overlap = if stacked { roe_model::impress::DEFAULT_OVERLAP_STACKED_PCT.round() as i32 } else { m.overlap_pct.unwrap_or(roe_model::impress::DEFAULT_OVERLAP_PCT).round() as i32 };
            plot.push_str(&format!(
                "<c:barChart><c:barDir val=\"{}\"/><c:grouping val=\"{g_bar}\"/><c:varyColors val=\"0\"/>{}{dl}<c:gapWidth val=\"{gap}\"/><c:overlap val=\"{overlap}\"/>{ids}</c:barChart>",
                if hbar { "bar" } else { "col" },
                sers("bar", &bars, &labs, r)
            ));
            if !lines.is_empty() {
                plot.push_str(&format!(
                    "<c:lineChart><c:grouping val=\"standard\"/><c:varyColors val=\"0\"/>{}<c:marker val=\"1\"/>{ids}</c:lineChart>",
                    sers("line", &lines, &labs, r)
                ));
            }
            if hbar {
                axes.push_str(&cat_ax("l", xl));
                axes.push_str(&val_ax(AX2, AX1, "b", yl, m.show_grid, pct));
            } else {
                axes.push_str(&cat_ax("b", xl));
                axes.push_str(&val_ax(AX2, AX1, "l", yl, m.show_grid, pct));
            }
        }
        ChartKind::Line | ChartKind::Stock => {
            plot.push_str(&format!(
                "<c:lineChart><c:grouping val=\"{g_line}\"/><c:varyColors val=\"0\"/>{}{dl}<c:marker val=\"1\"/>{ids}</c:lineChart>",
                sers("line", &all, &labs, r)
            ));
            axes.push_str(&cat_ax("b", xl));
            axes.push_str(&val_ax(AX2, AX1, "l", yl, m.show_grid, pct));
        }
        ChartKind::Area => {
            plot.push_str(&format!(
                "<c:areaChart><c:grouping val=\"{g_line}\"/><c:varyColors val=\"0\"/>{}{dl}{ids}</c:areaChart>",
                sers("area", &all, &labs, r)
            ));
            axes.push_str(&cat_ax("b", xl));
            axes.push_str(&val_ax(AX2, AX1, "l", yl, m.show_grid, pct));
        }
        ChartKind::Pie => {
            let first: Vec<_> = all.iter().copied().take(1).collect();
            plot.push_str(&format!(
                "<c:pieChart><c:varyColors val=\"1\"/>{}{dl}<c:firstSliceAng val=\"0\"/></c:pieChart>",
                sers("pie", &first, &labs, r)
            ));
        }
        ChartKind::Doughnut => {
            let first: Vec<_> = all.clone(); // 环形图支持多环,写出全部系列
            let hole = m.hole_size_pct.unwrap_or(roe_model::impress::DEFAULT_HOLE_SIZE_PCT).round().clamp(10.0, 90.0) as i32;
            plot.push_str(&format!(
                "<c:doughnutChart><c:varyColors val=\"1\"/>{}{dl}<c:firstSliceAng val=\"0\"/><c:holeSize val=\"{hole}\"/></c:doughnutChart>",
                sers("pie", &first, &labs, r)
            ));
        }
        ChartKind::Scatter => {
            plot.push_str(&format!(
                "<c:scatterChart><c:scatterStyle val=\"lineMarker\"/><c:varyColors val=\"0\"/>{}{dl}{ids}</c:scatterChart>",
                sers("scatter", &all, &labs, r)
            ));
            axes.push_str(&val_ax(AX1, AX2, "b", xl, false, false));
            axes.push_str(&val_ax(AX2, AX1, "l", yl, m.show_grid, false));
        }
        ChartKind::Radar => {
            plot.push_str(&format!(
                "<c:radarChart><c:radarStyle val=\"marker\"/><c:varyColors val=\"0\"/>{}{dl}{ids}</c:radarChart>",
                sers("radar", &all, &labs, r)
            ));
            axes.push_str(&cat_ax("b", ""));
            axes.push_str(&val_ax(AX2, AX1, "l", "", true, false));
        }
    }
    plot.push_str(&axes);

    let title = match &m.title {
        Some(t) if !t.trim().is_empty() => format!(
            "<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>{}</a:t></a:r></a:p></c:rich></c:tx><c:overlay val=\"0\"/></c:title><c:autoTitleDeleted val=\"0\"/>",
            esc(t)
        ),
        _ => "<c:autoTitleDeleted val=\"1\"/>".to_string(),
    };
    let legend = if m.show_legend {
        use roe_model::impress::LegendPos;
        let pos = match m.legend_pos {
            Some(LegendPos::Top) => "t",
            Some(LegendPos::Bottom) => "b",
            Some(LegendPos::Left) => "l",
            Some(LegendPos::Right) => "r",
            None => if matches!(m.kind, ChartKind::Pie | ChartKind::Doughnut) { "r" } else { "b" },
        };
        format!("<c:legend><c:legendPos val=\"{pos}\"/><c:overlay val=\"0\"/></c:legend>")
    } else {
        String::new()
    };
    let border = format!(
        "<c:spPr><a:solidFill><a:srgbClr val=\"FFFFFF\"/></a:solidFill><a:ln w=\"{}\"><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill></a:ln></c:spPr>",
        (m.border_width.max(0.0) * 12700.0).round() as i64,
        hex(&m.border_color)
    );

    let pivot_ext = match pivot_ref {
        Some(p) if !p.is_empty() => "<c:extLst><c:ext uri=\"{781A3756-C4B2-4CAC-9D66-4F8BD8637D16}\" xmlns:c14=\"http://schemas.microsoft.com/office/drawing/2007/8/2/chart\"><c14:pivotOptions><c14:dropZoneFilter val=\"1\"/><c14:dropZoneCategories val=\"1\"/><c14:dropZoneData val=\"1\"/><c14:dropZoneSeries val=\"1\"/><c14:dropZonesVisible val=\"1\"/></c14:pivotOptions></c:ext></c:extLst>",
        _ => "",
    };
    let pivot_src = match pivot_ref {
        Some(p) if !p.is_empty() => format!("<c:pivotSource><c:name>{}</c:name><c:fmtId val=\"0\"/></c:pivotSource>", esc(p)),
        _ => String::new(),
    };

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<c:chartSpace xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
<c:roundedCorners val=\"0\"/>{pivot_src}<c:chart>{title}<c:plotArea>{plot}</c:plotArea>{legend}<c:plotVisOnly val=\"1\"/><c:dispBlanksAs val=\"gap\"/></c:chart>{border}{pivot_ext}</c:chartSpace>"
    )
}

#[cfg(test)]
mod legend_pos_tests {
    use super::*;
    use roe_model::impress::LegendPos;
    use std::collections::HashMap;

    fn model(kind: &str, pos: Option<&str>) -> ChartModel {
        let mut v = serde_json::json!({
            "kind": kind, "title": "T", "x_labels": ["a", "b"],
            "series": [{"name": "S", "data": [1.0, 2.0]}], "show_legend": true
        });
        if let Some(p) = pos { v["legend_pos"] = serde_json::json!(p); }
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn writes_explicit_pos_and_keeps_old_defaults() {
        for (p, want) in [("Top", "t"), ("Bottom", "b"), ("Left", "l"), ("Right", "r")] {
            let xml = chart_to_xml(&model("Bar", Some(p)));
            assert!(xml.contains(&format!("<c:legendPos val=\"{want}\"/>")), "{p}");
        }
        assert!(chart_to_xml(&model("Bar", None)).contains("<c:legendPos val=\"b\"/>"));
        assert!(chart_to_xml(&model("Pie", None)).contains("<c:legendPos val=\"r\"/>"));
    }

    #[test]
    fn legend_pos_roundtrip() {
        for (p, want) in [("Left", LegendPos::Left), ("Right", LegendPos::Right), ("Top", LegendPos::Top), ("Bottom", LegendPos::Bottom)] {
            let xml = chart_to_xml(&model("Line", Some(p)));
            let back = crate::ooxml::chart_common::parse_ooxml_chart_xml(&xml, &HashMap::new(), &HashMap::new())
                .expect("parse back");
            assert_eq!(back.legend_pos, Some(want), "{p}");
        }
    }
}

#[cfg(test)]
mod pivot_source_write_tests {
    use super::*;

    fn model() -> ChartModel {
        serde_json::from_value(serde_json::json!({
            "kind": "Bar", "title": "T", "x_labels": ["a", "b"],
            "series": [{"name": "S1", "data": [1.0, 2.0]}], "show_legend": true
        })).unwrap()
    }

    #[test]
    fn pivot_source_written_before_chart() {
        let xml = chart_to_xml_xlsx_pivot(&model(), &["Sheet1"], Some("[roe.xlsx]Sheet1!PivotTable1"));
        let p = xml.find("<c:pivotSource>").expect("应含 pivotSource");
        assert!(xml.contains("<c:name>[roe.xlsx]Sheet1!PivotTable1</c:name><c:fmtId val=\"0\"/>"), "{xml}");
        assert!(p < xml.find("<c:chart>").unwrap());
        assert!(p > xml.find("<c:roundedCorners").unwrap());
        let e = xml.find("<c14:pivotOptions>").expect("应含 c14:pivotOptions");
        assert!(e > xml.find("</c:chart>").unwrap() && e < xml.find("</c:chartSpace>").unwrap());
        assert!(!xml.contains("<c:name>'"));
    }

    #[test]
    fn no_pivot_ref_means_no_pivot_source() {
        assert!(!chart_to_xml_xlsx_pivot(&model(), &["Sheet1"], None).contains("pivotSource"));
        assert!(!chart_to_xml_xlsx_pivot(&model(), &["Sheet1"], None).contains("pivotOptions"));
        assert!(!chart_to_xml_xlsx(&model(), &["Sheet1"]).contains("pivotSource"));
    }
}
