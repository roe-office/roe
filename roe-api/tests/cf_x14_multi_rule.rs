// v349: x14 条件格式多规则块 + containsText/notContainsText/expression。
// tdf113013: expression IF(A1<>Sheet2!A1,1,0) 红底 A1:B2
// tdf139021: A1 containsText(黄) / A2 notContainsText(绿),各自独立块
// tdf139928: 同一块内 3 条规则(beginsWith h 黄 p2 / endsWith o 绿 p3 / containsText l 浅蓝 p1),A1="hello" 三条全中,p1 最后画 -> 浅蓝
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile_geometry::{col_x_px, row_y_px};

fn sample(n: &str) -> String {
    format!("{}/../test_samples/xlsx/sc_data_xlsx__{}.xlsx", env!("CARGO_MANIFEST_DIR"), n)
}

fn conds(n: &str) -> Vec<String> {
    let wb = open_calc(&sample(n)).expect("open failed");
    wb.sheets[0].cond_formats.iter().filter_map(|r| match &r.kind {
        roe_model::calc::ConditionalFormatKind::CellFormat { condition, .. } => Some(condition.clone()),
        _ => None,
    }).collect()
}

/// 渲染 sheet0,返回若干 (row,col) 单元格右侧靠边处的 RGB
fn px(n: &str, cells: &[(u32, u32)]) -> Vec<(u8, u8, u8)> {
    let wb = open_calc(&sample(n)).expect("open failed");
    let mut renderer = roe_api::test_support::new_renderer(&wb);
    renderer.sheet_idx = 0;
    let (vw, vh, pts) = {
        let sheet = &wb.sheets[0];
        let cfg = &renderer.config;
        let vw = col_x_px(sheet, 20, cfg) as u32 + 1;
        let vh = row_y_px(sheet, 50, cfg) as u32 + 1;
        let pts: Vec<(u32, u32)> = cells.iter().map(|&(r, c)| {
            let x = (col_x_px(sheet, c + 1, cfg) as u32).saturating_sub(6);
            let y = row_y_px(sheet, r, cfg) as u32 + 4;
            (x, y)
        }).collect();
        (vw, vh, pts)
    };
    let mut buf = vec![0u8; (vw as usize) * (vh as usize) * 4];
    assert!(renderer.render_viewport_into(0.0, 0.0, vw, vh, 100, 0.0, 0.0, &mut buf), "render failed");
    pts.iter().map(|&(x, y)| {
        let i = ((y * vw + x) * 4) as usize;
        (buf[i], buf[i + 1], buf[i + 2])
    }).collect()
}

#[test]
fn tdf113013_expression_rule_parsed() {
    let c = conds("tdf113013");
    assert!(c.iter().any(|s| s.starts_with("expr:")), "应解析出 expr: 规则,实际 {:?}", c);
}

#[test]
fn tdf139021_text_rules_parsed() {
    let c = conds("tdf139021");
    assert!(c.iter().any(|s| s.starts_with("text_contains:")), "缺 text_contains,实际 {:?}", c);
    assert!(c.iter().any(|s| s.starts_with("text_not_contains:")), "缺 text_not_contains,实际 {:?}", c);
}

#[test]
fn tdf139928_three_rules_in_one_block_parsed() {
    let c = conds("tdf139928");
    assert!(c.iter().any(|s| s.starts_with("begins_with:")), "缺 begins_with,实际 {:?}", c);
    assert!(c.iter().any(|s| s.starts_with("ends_with:")), "缺 ends_with,实际 {:?}", c);
    assert!(c.iter().any(|s| s.starts_with("text_contains:")), "缺 text_contains,实际 {:?}", c);
}

#[test]
fn tdf113013_pixels_red() {
    // 公式 IF(A1<>Sheet2!A1,1,0) 相对引用:Sheet1 {A1=1,B1=2,A2=2,B2=1} vs Sheet2 {1,0,0,1}
    // -> 只有 B1、A2 不同命中红;A1、B2 相同不命中
    let p = px("tdf113013", &[(0, 0), (0, 1), (1, 0), (1, 1)]);
    let is_red = |c: &(u8, u8, u8)| c.0 > 150 && c.1 < 60 && c.2 < 60;
    assert!(!is_red(&p[0]), "A1 两表相同,不应为红,实际 {:?}", p[0]);
    assert!(is_red(&p[1]), "B1 应为红(255,0,0),实际 {:?}", p[1]);
    assert!(is_red(&p[2]), "A2 应为红(255,0,0),实际 {:?}", p[2]);
    assert!(!is_red(&p[3]), "B2 两表相同,不应为红,实际 {:?}", p[3]);
}

#[test]
fn tdf139021_pixels_yellow_green() {
    let p = px("tdf139021", &[(0, 0), (1, 0)]);
    assert!(p[0].0 > 200 && p[0].1 > 200 && p[0].2 < 60, "A1 应为黄(255,255,0),实际 {:?}", p[0]);
    assert!(p[1].1 > 180 && p[1].0 < 180 && p[1].2 < 120, "A2 应为绿(146,208,80),实际 {:?}", p[1]);
}

#[test]
fn tdf139928_pixel_light_blue() {
    let p = px("tdf139928", &[(0, 0)]);
    assert!(p[0].0 < 60 && p[0].1 > 140 && p[0].2 > 200, "A1 应为浅蓝(0,176,240),实际 {:?}", p[0]);
}

// tdf122102: A3 containsText 比较值是跨表 Munka1!$A$1 -> 红;
// A4 notContainsText 比较值 Munka1!$A$2,颜色是 theme=0 tint=-0.25 -> 浅灰
#[test]
fn tdf122102_cross_sheet_text_and_theme_color() {
    let p = px("tdf122102", &[(2, 0), (3, 0)]);
    assert!(p[0].0 > 150 && p[0].1 < 60 && p[0].2 < 60, "A3 应为红(255,0,0),实际 {:?}", p[0]);
    let g = p[1];
    let near_gray = |v: u8| (v as i32 - 191).abs() < 25;
    assert!(near_gray(g.0) && near_gray(g.1) && near_gray(g.2), "A4 应为浅灰(约191),实际 {:?}", g);
}
