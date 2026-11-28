//! OMML 文本中「数学字母数字符号」(U+1D400 区)的归一化。
//!
//! PowerPoint 写 OMML 时,变量常以 Unicode 数学斜体字符存放
//! (如 U+1D44E 的 𝑎、U+1D715 的 𝜕)。这里转成 LaTeX 能稳定处理的形式:
//! 斜体拉丁字母 -> 普通 ASCII 字母(数学模式默认斜体);
//! 斜体希腊字母 -> \alpha 等命令(命令后带空格,避免与后续字母粘连);
//! 其余字符原样保留(粗体/花体/黑板粗体等暂不处理,为已知局限)。
//! 希腊字母变体按码点对应 KaTeX 约定(U+03B5 -> \varepsilon,U+03F5 -> \epsilon 等)。

const GREEK_CAP: [&str; 25] = [
    "A", "B", "\\Gamma ", "\\Delta ", "E", "Z", "H", "\\Theta ", "I", "K",
    "\\Lambda ", "M", "N", "\\Xi ", "O", "\\Pi ", "P", "\\Theta ", "\\Sigma ", "T",
    "\\Upsilon ", "\\Phi ", "X", "\\Psi ", "\\Omega ",
];

const GREEK_SMALL: [&str; 25] = [
    "\\alpha ", "\\beta ", "\\gamma ", "\\delta ", "\\varepsilon ", "\\zeta ", "\\eta ",
    "\\theta ", "\\iota ", "\\kappa ", "\\lambda ", "\\mu ", "\\nu ", "\\xi ", "o",
    "\\pi ", "\\rho ", "\\varsigma ", "\\sigma ", "\\tau ", "\\upsilon ", "\\varphi ",
    "\\chi ", "\\psi ", "\\omega ",
];

/// U+1D715 起的 7 个:∂ ϵ ϑ ϰ ϕ ϱ ϖ
const GREEK_VARIANT: [&str; 7] = [
    "\\partial ", "\\epsilon ", "\\vartheta ", "\\varkappa ", "\\phi ", "\\varrho ", "\\varpi ",
];

pub(crate) fn normalize_math_text(s: &str) -> String {
    // 快速路径:不含数学字母数字区字符就原样返回
    if !s.chars().any(|c| c == '\u{210E}' || ('\u{1D434}'..='\u{1D71B}').contains(&c)) {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        let c = ch as u32;
        match c {
            0x210E => out.push('h'),
            0x1D434..=0x1D44D => out.push((b'A' + (c - 0x1D434) as u8) as char),
            0x1D44E..=0x1D467 => out.push((b'a' + (c - 0x1D44E) as u8) as char),
            0x1D6E2..=0x1D6FA => out.push_str(GREEK_CAP[(c - 0x1D6E2) as usize]),
            0x1D6FB => out.push_str("\\nabla "),
            0x1D6FC..=0x1D714 => out.push_str(GREEK_SMALL[(c - 0x1D6FC) as usize]),
            0x1D715..=0x1D71B => out.push_str(GREEK_VARIANT[(c - 0x1D715) as usize]),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::docx::parse_omml_to_latex;

    #[test]
    fn italic_latin_to_ascii() {
        assert_eq!(normalize_math_text("\u{1D44E}=\u{1D44F}"), "a=b");
        assert_eq!(normalize_math_text("\u{210E}"), "h");
        assert_eq!(normalize_math_text("\u{1D434}\u{1D450}"), "Ac");
    }

    #[test]
    fn italic_greek_to_commands() {
        assert_eq!(normalize_math_text("\u{1D715}"), "\\partial ");
        assert_eq!(normalize_math_text("\u{1D6FC}"), "\\alpha ");
        assert_eq!(normalize_math_text("\u{1D6E4}"), "\\Gamma ");
        assert_eq!(normalize_math_text("\u{1D6FB}"), "\\nabla ");
    }

    #[test]
    fn other_chars_unchanged() {
        assert_eq!(normalize_math_text("x+1=2"), "x+1=2");
        assert_eq!(normalize_math_text("\u{1D400}"), "\u{1D400}"); // 粗体暂不处理
        assert_eq!(normalize_math_text("中文"), "中文");
    }

    #[test]
    fn pptx_style_omml_fraction() {
        // 结构取自 import-mce.pptx:oMathPara 带 xmlns、m:r 内含 a:rPr、字符为数学斜体
        let xml = concat!(
            r#"<m:oMathPara xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">"#,
            r#"<m:oMathParaPr><m:jc m:val="centerGroup"/></m:oMathParaPr><m:oMath>"#,
            r#"<m:r><a:rPr lang="en-US" i="1"><a:latin typeface="Cambria Math"/></a:rPr><m:t>"#, "\u{1D44E}", r#"</m:t></m:r>"#,
            r#"<m:r><a:rPr lang="en-US"><a:latin typeface="Cambria Math"/></a:rPr><m:t>=</m:t></m:r>"#,
            r#"<m:f><m:fPr><m:ctrlPr><a:rPr lang="en-US"/></m:ctrlPr></m:fPr>"#,
            r#"<m:num><m:r><a:rPr lang="en-US"/><m:t>"#, "\u{1D44F}", r#"</m:t></m:r></m:num>"#,
            r#"<m:den><m:r><a:rPr lang="en-US"/><m:t>"#, "\u{1D450}", r#"</m:t></m:r></m:den>"#,
            r#"</m:f></m:oMath></m:oMathPara>"#,
        );
        assert_eq!(parse_omml_to_latex(xml), "a=\\frac{b}{c}");
    }

    #[test]
    fn pptx_style_omml_partial() {
        let xml = concat!(
            r#"<m:oMathPara xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:oMath>"#,
            r#"<m:r><a:rPr lang="fr-FR"/><m:t>"#, "\u{1D715}", r#"</m:t></m:r></m:oMath></m:oMathPara>"#,
        );
        assert_eq!(parse_omml_to_latex(xml).trim(), "\\partial");
    }
}
