//! PPTX 公式导入:<a14:m>(OMML)预处理与后处理。
//!
//! 解析前 extract_math:把幻灯片 XML 里每个 <a14:m>…</a14:m> 换成占位 run
//! (文本为 \u{FFFC}M{序号}\u{FFFC}),原 OMML 存入列表,并去掉含公式的
//! mc:AlternateContent 里的 mc:Fallback(回退图,避免重复形状)。
//! 解析后 apply_math:遍历形状内所有 run,认出占位符,OMML -> LaTeX -> Formula。
//! 此时 run.font_size 已是样式继承后的真实字号,公式按该字号烘焙(base_pt 记录之)。

use roe_model::common::CellContent;
use roe_model::impress::{Shape, ShapeContent};
use roe_model::writer::{Formula, Paragraph};

const MARK: char = '\u{FFFC}';
const DEFAULT_MATH_PT: f32 = 18.0;

/// 找 <a14:m> 开标签:返回 (开标签起点, 开标签结束之后的位置)。自闭合形式忽略。
fn find_math_open(s: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(i) = s[from..].find("<a14:m") {
        let st = from + i;
        let after = &s[st + 6..];
        match after.chars().next() {
            Some('>') => return Some((st, st + 7)),
            Some(c) if c.is_whitespace() => {
                let g = after.find('>')?;
                let end = st + 6 + g + 1;
                if s[..end].ends_with("/>") { from = end; continue; }
                return Some((st, end));
            }
            _ => from = st + 6,
        }
    }
    None
}

/// 含 <a14:m 的 mc:AlternateContent 块:剔除其中的 mc:Fallback。
fn strip_math_fallback(xml: &str) -> String {
    const OPEN: &str = "<mc:AlternateContent";
    const CLOSE: &str = "</mc:AlternateContent>";
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(s) = rest.find(OPEN) {
        let after = &rest[s..];
        let e = match after.find(CLOSE) { Some(e) => e + CLOSE.len(), None => break };
        let block = &after[..e];
        out.push_str(&rest[..s]);
        if block.contains("<a14:m") {
            if let (Some(fs), Some(fe)) = (block.find("<mc:Fallback"), block.find("</mc:Fallback>")) {
                if fs < fe {
                    out.push_str(&block[..fs]);
                    out.push_str(&block[fe + "</mc:Fallback>".len()..]);
                    rest = &after[e..];
                    continue;
                }
            }
        }
        out.push_str(block);
        rest = &after[e..];
    }
    out.push_str(rest);
    out
}

/// 返回 (替换后的 XML, 按序号排列的 OMML 片段)。无公式时原样返回。
pub(crate) fn extract_math(xml: &str) -> (String, Vec<String>) {
    if !xml.contains("<a14:m") {
        return (xml.to_string(), Vec::new());
    }
    let xml = strip_math_fallback(xml);
    let mut out = String::with_capacity(xml.len());
    let mut items: Vec<String> = Vec::new();
    let mut rest: &str = &xml;
    while let Some((st, open_end)) = find_math_open(rest) {
        let Some(close_rel) = rest[open_end..].find("</a14:m>") else { break };
        let close = open_end + close_rel;
        out.push_str(&rest[..st]);
        out.push_str(&format!("<a:r><a:t>{}M{}{}</a:t></a:r>", MARK, items.len(), MARK));
        items.push(rest[open_end..close].to_string());
        rest = &rest[close + "</a14:m>".len()..];
    }
    out.push_str(rest);
    (out, items)
}

fn parse_marker(text: &str) -> Option<usize> {
    let t = text.strip_prefix(MARK)?.strip_suffix(MARK)?;
    t.strip_prefix('M')?.parse().ok()
}

/// OMML 片段 -> Formula(按 size_pt 烘焙)。LaTeX 为空返回 None。
pub(crate) fn build_formula(omml: &str, size_pt: f32) -> Option<Formula> {
    let latex = super::docx::parse_omml_to_latex(omml).trim().to_string();
    if latex.is_empty() { return None; }
    let fs = size_pt as f64;
    let (width_pt, height_pt, depth_pt) = match roe_formula::latex_layout_size(&latex, fs) {
        Ok((w, h, d)) => (w as f32, h as f32, d as f32),
        Err(_) => match roe_formula::latex_to_mathml(&latex) {
            Ok(m) => {
                let (w, h) = roe_formula::estimate_size_from_mathml(&m);
                (w as f32, h as f32, 0.0)
            }
            Err(_) => (0.0, 0.0, 0.0),
        },
    };
    let display_list = roe_formula::latex_to_display_list(&latex, fs).unwrap_or_default();
    Some(Formula {
        latex, width_pt, height_pt, depth_pt, display_list,
        needs_vertical_strike: false,
        base_pt: size_pt,
    })
}

fn apply_para(p: &mut Paragraph, omml: &[String]) {
    for run in p.runs.iter_mut() {
        let Some(idx) = parse_marker(&run.text) else { continue };
        let size = run.font_size.unwrap_or(DEFAULT_MATH_PT);
        match omml.get(idx).and_then(|c| build_formula(c, size)) {
            Some(f) => {
                run.text = MARK.to_string();
                run.formula = Some(f);
            }
            None => run.text.clear(),
        }
    }
}

fn apply_shape(sh: &mut Shape, omml: &[String]) {
    match &mut sh.content {
        ShapeContent::Text(paras) => {
            for p in paras.iter_mut() { apply_para(p, omml); }
        }
        ShapeContent::Group { children, .. } => {
            for c in children.iter_mut() { apply_shape(c, omml); }
        }
        ShapeContent::Table(t) => {
            for row in t.rows.iter_mut() {
                for cell in row.cells.iter_mut() {
                    for c in cell.content.iter_mut() {
                        if let CellContent::Paragraph(p) = c { apply_para(p, omml); }
                    }
                }
            }
        }
        _ => {}
    }
}

pub(crate) fn apply_math(shapes: &mut [Shape], omml: &[String]) {
    if omml.is_empty() { return; }
    for sh in shapes.iter_mut() { apply_shape(sh, omml); }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLIDE: &str = concat!(
        r#"<p:spTree><mc:AlternateContent xmlns:mc="m"><mc:Choice xmlns:a14="x" Requires="a14"><p:sp><p:txBody><a:p>"#,
        r#"<a14:m><m:oMathPara xmlns:m="y"><m:oMath><m:r><m:t>x</m:t></m:r></m:oMath></m:oMathPara></a14:m>"#,
        r#"<a:endParaRPr lang="en-US"/></a:p></p:txBody></p:sp></mc:Choice>"#,
        r#"<mc:Fallback><p:sp><p:nvSpPr><p:cNvPr id="4" name="fb"/></p:nvSpPr></p:sp></mc:Fallback>"#,
        r#"</mc:AlternateContent></p:spTree>"#,
    );

    #[test]
    fn extract_replaces_math_and_drops_fallback() {
        let (out, items) = extract_math(SLIDE);
        assert_eq!(items.len(), 1);
        assert!(items[0].starts_with("<m:oMathPara"));
        assert!(!out.contains("<a14:m"), "公式应被占位 run 替换");
        assert!(!out.contains("Fallback") && !out.contains("name=\"fb\""), "回退图应被剔除");
        assert!(out.contains("\u{FFFC}M0\u{FFFC}"));
    }

    #[test]
    fn extract_without_math_is_identity() {
        let xml = "<p:spTree><a:p><a:r><a:t>hi</a:t></a:r></a:p></p:spTree>";
        let (out, items) = extract_math(xml);
        assert_eq!(out, xml);
        assert!(items.is_empty());
    }

    #[test]
    fn marker_roundtrip() {
        assert_eq!(parse_marker("\u{FFFC}M12\u{FFFC}"), Some(12));
        assert_eq!(parse_marker("abc"), None);
        assert_eq!(parse_marker("\u{FFFC}"), None);
    }

    #[test]
    fn build_formula_from_pptx_omml() {
        let omml = concat!(
            r#"<m:oMathPara xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:oMath>"#,
            r#"<m:r><a:rPr lang="en-US"/><m:t>"#, "\u{1D44E}", r#"</m:t></m:r>"#,
            r#"<m:r><a:rPr lang="en-US"/><m:t>=</m:t></m:r>"#,
            r#"<m:f><m:num><m:r><a:rPr lang="en-US"/><m:t>"#, "\u{1D44F}", r#"</m:t></m:r></m:num>"#,
            r#"<m:den><m:r><a:rPr lang="en-US"/><m:t>"#, "\u{1D450}", r#"</m:t></m:r></m:den></m:f>"#,
            r#"</m:oMath></m:oMathPara>"#,
        );
        let f = build_formula(omml, 18.0).expect("应生成公式");
        assert_eq!(f.latex, "a=\\frac{b}{c}");
        assert!(f.width_pt > 0.0 && f.height_pt > 0.0);
        assert_eq!(f.base_pt, 18.0);
    }
}
