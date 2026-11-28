//! Impress 公式矢量绘制(移植自 roe-writer/tile_formula.rs,改用本模块的字形函数)。
//!
//! 坐标约定:DisplayList 的 x 从公式左边界起,y 从公式框顶部向下量(y=height 为基线),
//! 单位是烘焙字号下的 pt;scale 为 pt->像素 的缩放(= 实际字号px / Formula.base_pt)。
//! 所有指令都经过 transform,形状旋转/翻转时公式随之变换。
//! 子模块,可访问父模块私有的 ImpressBrush / ImpressPen / render_glyph_run_impress。

use super::{render_glyph_run_impress, ImpressBrush, ImpressPen};
use ratex_types::{DisplayItem, DisplayList, PathCommand};
use roe_model::writer::Run;
use tiny_skia::{FillRule, Paint, PathBuilder, PixmapMut, Rect, Stroke, Transform};

/// RaTeX 颜色 -> RGBA8。tint 非空时,纯黑(RaTeX 默认色)换成 tint,
/// 其余(如 \color{red})保留原色。
fn to_rgba(c: ratex_types::Color, tint: Option<[u8; 4]>) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (r, g, b, a) = (q(c.r), q(c.g), q(c.b), q(c.a));
    match tint {
        Some(t) if r == 0 && g == 0 && b == 0 => [t[0], t[1], t[2], a],
        _ => [r, g, b, a],
    }
}

fn paint(c: [u8; 4]) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c[0], c[1], c[2], c[3]);
    p.anti_alias = true;
    p
}

/// 段落是否「只含一个可绘制的公式 run(其余 run 文本全为空白)」。是则返回该 run 下标。
/// 含多个公式、有非空白文字、或 display_list 为空(RaTeX 排版失败)时返回 None,
/// 调用方应退回显示 LaTeX 源码文字。
pub(super) fn single_formula_run(runs: &[Run]) -> Option<usize> {
    let mut found = None;
    for (i, r) in runs.iter().enumerate() {
        match &r.formula {
            Some(f) if !f.display_list.items.is_empty() && found.is_none() => found = Some(i),
            Some(_) => return None,
            None => {
                if !r.text.trim().is_empty() {
                    return None;
                }
            }
        }
    }
    found
}

/// 绘制公式。left_px/top_px 为公式框左上角的像素坐标。
pub(super) fn draw_formula(
    pixmap: &mut PixmapMut,
    transform: Transform,
    font_context: &mut parley::FontContext,
    layout_context: &mut parley::LayoutContext<ImpressBrush>,
    list: &DisplayList,
    left_px: f32,
    top_px: f32,
    scale: f32,
    tint: Option<[u8; 4]>,
) {
    for item in &list.items {
        match item {
            DisplayItem::Line { x, y, width, thickness, color, .. } => {
                // 虚线(\hdashline)暂按实线画,与 Writer 一致
                let x0 = left_px + *x as f32 * scale;
                let w = *width as f32 * scale;
                let t = (*thickness as f32 * scale).max(0.5);
                let yy = top_px + *y as f32 * scale;
                if let Some(r) = Rect::from_xywh(x0, yy - t / 2.0, w, t) {
                    pixmap.fill_rect(r, &paint(to_rgba(*color, tint)), transform, None);
                }
            }
            DisplayItem::Rect { x, y, width, height, color } => {
                let x0 = left_px + *x as f32 * scale;
                let y0 = top_px + *y as f32 * scale;
                if let Some(r) = Rect::from_xywh(x0, y0, *width as f32 * scale, *height as f32 * scale) {
                    pixmap.fill_rect(r, &paint(to_rgba(*color, tint)), transform, None);
                }
            }
            DisplayItem::Path { x, y, commands, fill, color } => {
                let ox = left_px + *x as f32 * scale;
                let oy = top_px + *y as f32 * scale;
                let mut pb = PathBuilder::new();
                for cmd in commands {
                    match cmd {
                        PathCommand::MoveTo { x, y } => pb.move_to(ox + *x as f32 * scale, oy + *y as f32 * scale),
                        PathCommand::LineTo { x, y } => pb.line_to(ox + *x as f32 * scale, oy + *y as f32 * scale),
                        PathCommand::CubicTo { x1, y1, x2, y2, x, y } => pb.cubic_to(
                            ox + *x1 as f32 * scale, oy + *y1 as f32 * scale,
                            ox + *x2 as f32 * scale, oy + *y2 as f32 * scale,
                            ox + *x as f32 * scale, oy + *y as f32 * scale,
                        ),
                        PathCommand::QuadTo { x1, y1, x, y } => pb.quad_to(
                            ox + *x1 as f32 * scale, oy + *y1 as f32 * scale,
                            ox + *x as f32 * scale, oy + *y as f32 * scale,
                        ),
                        PathCommand::Close => pb.close(),
                    }
                }
                if let Some(path) = pb.finish() {
                    let p = paint(to_rgba(*color, tint));
                    if *fill {
                        pixmap.fill_path(&path, &p, FillRule::Winding, transform, None);
                    } else {
                        let mut st = Stroke::default();
                        st.width = 1.0; // RaTeX Path 未提供线宽,与 Writer 一致暂用 1.0
                        pixmap.stroke_path(&path, &p, &st, transform, None);
                    }
                }
            }
            DisplayItem::GlyphPath { x, y, scale: glyph_scale, font, char_code, color } => {
                let Some(ch) = char::from_u32(*char_code) else { continue };
                // GlyphPath.scale 就是该字形的字号(pt),再乘 pt->px 缩放
                let size_px = *glyph_scale as f32 * scale;
                let col = to_rgba(*color, tint);
                let text = ch.to_string();
                let mut b = layout_context.ranged_builder(font_context, &text, 1.0, true);
                // deco 必须为 0,否则 render_glyph_run_impress 会触发上标位移/下划线
                b.push_default(parley::StyleProperty::Brush(ImpressBrush { color: col, deco: 0, hl: [0, 0, 0, 0] }));
                b.push_default(parley::StyleProperty::FontSize(size_px));
                b.push_default(parley::StyleProperty::FontFamily(parley::FontFamily::named(font)));
                let mut layout: parley::Layout<ImpressBrush> = b.build(&text);
                layout.break_all_lines(Some(size_px * 4.0));
                let px = left_px + *x as f32 * scale;
                let py_baseline = top_px + *y as f32 * scale; // y 即基线位置
                for line in layout.lines() {
                    for it in line.items() {
                        let parley::PositionedLayoutItem::GlyphRun(gr) = it else { continue };
                        let mut pen = ImpressPen::new(&mut *pixmap, transform);
                        // render_glyph_run_impress 内部会再叠加 baseline(),预先减掉(同 Writer 的修复)
                        render_glyph_run_impress(&gr, &mut pen, px, py_baseline - gr.baseline());
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use roe_model::writer::Formula;

    fn rect_list() -> DisplayList {
        let mut l = DisplayList::default();
        l.items.push(DisplayItem::Rect {
            x: 2.0, y: 2.0, width: 10.0, height: 10.0,
            color: ratex_types::Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 },
        });
        l
    }

    #[test]
    fn rect_is_drawn_and_black_is_tinted() {
        let mut pm = tiny_skia::Pixmap::new(40, 40).unwrap();
        let mut fc = parley::FontContext::new();
        let mut lc: parley::LayoutContext<ImpressBrush> = parley::LayoutContext::new();
        {
            let mut m = pm.as_mut();
            draw_formula(&mut m, Transform::identity(), &mut fc, &mut lc, &rect_list(), 0.0, 0.0, 1.0, Some([200, 0, 0, 255]));
        }
        let p = pm.pixel(6, 6).unwrap();
        assert_eq!(p.alpha(), 255);
        assert!(p.red() > 150 && p.green() < 50, "纯黑应被换成 tint 色");
        assert_eq!(pm.pixel(30, 30).unwrap().alpha(), 0, "公式框外不应有像素");
    }

    #[test]
    fn single_formula_run_rules() {
        let f = Formula { display_list: rect_list(), ..Default::default() };
        let fr = Run { text: "\u{FFFC}".into(), formula: Some(f.clone()), ..Default::default() };
        let blank = Run { text: "  ".into(), ..Default::default() };
        let word = Run { text: "已知".into(), ..Default::default() };
        let empty_fr = Run { text: "\u{FFFC}".into(), formula: Some(Formula::default()), ..Default::default() };
        assert_eq!(single_formula_run(&[fr.clone()]), Some(0));
        assert_eq!(single_formula_run(&[blank.clone(), fr.clone()]), Some(1));
        assert_eq!(single_formula_run(&[word.clone(), fr.clone()]), None, "有文字=混排");
        assert_eq!(single_formula_run(&[fr.clone(), fr.clone()]), None, "两个公式=混排");
        assert_eq!(single_formula_run(&[empty_fr]), None, "排版失败的公式退回文字");
        assert_eq!(single_formula_run(&[word]), None);
    }
}
