// v347: x14 扩展里的 cellIs 条件格式(extLst/x14:cfRule)。
// 样本 conditional_fmt_checkpriority:
//   A1: containsText "ABC" 红(priority 4) + x14 cellIs = Sheet2!$A$1 绿(priority 3) -> 3 号胜,绿
//   A3: containsText "BAC" 红(priority 1) + x14 cellIs = Sheet2!$A$2 绿(priority 2) -> 1 号胜,红
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile_geometry::{col_x_px, row_y_px};

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_data_xlsx__conditional_fmt_checkpriority.xlsx");

fn pixel(buf: &[u8], vw: u32, x: u32, y: u32) -> (u8, u8, u8) {
    let i = ((y * vw + x) * 4) as usize;
    (buf[i], buf[i + 1], buf[i + 2])
}

#[test]
fn x14_cellis_rules_are_parsed() {
    let wb = open_calc(SAMPLE).expect("open failed");
    let n = wb.sheets[0].cond_formats.iter().filter(|r| match &r.kind {
        roe_model::calc::ConditionalFormatKind::CellFormat { condition, .. } => condition.starts_with("eq:"),
        _ => false,
    }).count();
    assert_eq!(n, 2, "应解析出 2 条 x14 cellIs(eq:) 规则,实际 {}", n);
}

#[test]
fn priority_decides_cell_color() {
    let wb = open_calc(SAMPLE).expect("open failed");
    let mut renderer = roe_api::test_support::new_renderer(&wb);
    renderer.sheet_idx = 0;
    let sheet = &wb.sheets[0];
    let cfg = &renderer.config;
    let vw = col_x_px(sheet, 20, cfg) as u32 + 1;
    let vh = row_y_px(sheet, 50, cfg) as u32 + 1;
    // 取单元格右侧靠边处采样,避开左侧文字
    let at = |r: u32, c: u32| ((col_x_px(sheet, c + 1, cfg) as u32).saturating_sub(6), row_y_px(sheet, r, cfg) as u32 + 4);
    let (a1x, a1y) = at(0, 0);
    let (a3x, a3y) = at(2, 0);
    let mut buf = vec![0u8; (vw as usize) * (vh as usize) * 4];
    assert!(renderer.render_viewport_into(0.0, 0.0, vw, vh, 100, 0.0, 0.0, &mut buf), "render failed");
    let a1 = pixel(&buf, vw, a1x, a1y);
    let a3 = pixel(&buf, vw, a3x, a3y);
    assert!(a1.1 > 150 && a1.0 < 60, "A1 应为绿(0,176,80),实际 RGB={:?}", a1);
    assert!(a3.0 > 200 && a3.1 < 60, "A3 应为红(255,0,0),实际 RGB={:?}", a3);
}
